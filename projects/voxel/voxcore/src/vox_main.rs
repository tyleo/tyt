use crate::{
    BVoxClip, BVoxHierarchyNode, BVoxLayer, BVoxMaterial, BVoxObject, BVoxPalette, BVoxProperty,
    BVoxValuePool, BVoxValuePoolValue, BVoxVoxel, Error, Result, TakenExt, VoxClip, VoxClipPose,
    VoxEffectivePalette, VoxExt, VoxGcRemap, VoxHierarchyNode, VoxHierarchyNodeKind, VoxObject,
    VoxPalette, VoxState, VoxTrackIndex, VoxValue, VoxValuePool, check_clip, check_move_index,
    check_node_transform, first_cycle_node_index,
};
use branded_id::{IdVec, RangeExt, U32Id, soa::IdRemap};
use std::{
    collections::{HashMap, HashSet},
    mem,
};
use ty_math::{TyTransformF64, TyVector3I32, TyVector3U32};

/// The in-memory state of a voxel model.
///
/// Ids are meaningful only within this state. Every mutation checks the
/// cross-references it could break, so a state reached through the public API
/// never violates a referential rule. The read API lives on [`VoxState`],
/// reached through [`state`](Self::state) and forwarded here.
///
/// `T` is the ext carried alongside the scene, a [`VoxExt`]. The core never
/// reads it. A mutation that retains, releases, repaints, sets, moves, or
/// renumbers tells the ext through its hooks. A hook error surfaces as the
/// mutation's error.
#[derive(Debug, Default)]
pub struct VoxMain<T = ()> {
    /// The scene.
    state: VoxState,

    /// The user extension.
    ext: T,
}

impl<T: VoxExt> VoxMain<T> {
    /// Takes the ext off the state, leaving the scene as a bare state. A
    /// conversion that drops or replaces a foreign ext makes the drop explicit
    /// here.
    pub fn take_ext(self) -> TakenExt<T> {
        TakenExt {
            main: VoxMain {
                state: self.state,
                ext: (),
            },
            ext: self.ext,
        }
    }

    /// The scene, for reading. The hooks see the same value.
    pub fn state(&self) -> &VoxState {
        &self.state
    }

    /// Forwards [`VoxState::validate`].
    pub fn validate(&self) -> Result<()> {
        self.state.validate()
    }

    /// Forwards [`VoxState::clip`].
    pub fn clip(&self, id: U32Id<BVoxClip>) -> Option<&VoxClip> {
        self.state.clip(id)
    }

    /// Forwards [`VoxState::clip_count`].
    pub fn clip_count(&self) -> usize {
        self.state.clip_count()
    }

    /// Forwards [`VoxState::iter_clips`].
    pub fn iter_clips(&self) -> impl Iterator<Item = (U32Id<BVoxClip>, &VoxClip)> + '_ {
        self.state.iter_clips()
    }

    /// Forwards [`VoxState::clip_ids_by_name`].
    pub fn clip_ids_by_name(&self) -> Result<HashMap<&str, U32Id<BVoxClip>>> {
        self.state.clip_ids_by_name()
    }

    /// Forwards [`VoxState::sample_clip`].
    pub fn sample_clip(&self, id: U32Id<BVoxClip>, time: f64) -> Result<VoxClipPose> {
        self.state.sample_clip(id, time)
    }

    /// Forwards [`VoxState::clip_ids_driving_hierarchy_node`].
    pub fn clip_ids_driving_hierarchy_node(
        &self,
        id: U32Id<BVoxHierarchyNode>,
    ) -> Vec<U32Id<BVoxClip>> {
        self.state.clip_ids_driving_hierarchy_node(id)
    }

    /// Forwards [`VoxState::clip_ids_driving_palette`].
    pub fn clip_ids_driving_palette(&self, id: U32Id<BVoxPalette>) -> Vec<U32Id<BVoxClip>> {
        self.state.clip_ids_driving_palette(id)
    }

    /// Forwards [`VoxState::hierarchy_node`].
    pub fn hierarchy_node(&self, id: U32Id<BVoxHierarchyNode>) -> Option<&VoxHierarchyNode> {
        self.state.hierarchy_node(id)
    }

    /// Forwards [`VoxState::hierarchy_node_count`].
    pub fn hierarchy_node_count(&self) -> usize {
        self.state.hierarchy_node_count()
    }

    /// Forwards [`VoxState::iter_hierarchy_nodes`].
    pub fn iter_hierarchy_nodes(
        &self,
    ) -> impl Iterator<Item = (U32Id<BVoxHierarchyNode>, &VoxHierarchyNode)> + '_ {
        self.state.iter_hierarchy_nodes()
    }

    /// Forwards [`VoxState::material_value`].
    pub fn material_value(
        &self,
        palette_id: U32Id<BVoxPalette>,
        material_id: U32Id<BVoxMaterial>,
        property_id: U32Id<BVoxProperty>,
    ) -> Option<(&VoxValuePool, U32Id<BVoxValuePoolValue>)> {
        self.state
            .material_value(palette_id, material_id, property_id)
    }

    /// Forwards [`VoxState::iter_objects`].
    pub fn iter_objects(&self) -> impl Iterator<Item = (U32Id<BVoxObject>, &VoxObject)> + '_ {
        self.state.iter_objects()
    }

    /// Forwards [`VoxState::object`].
    pub fn object(&self, id: U32Id<BVoxObject>) -> Option<&VoxObject> {
        self.state.object(id)
    }

    /// Forwards [`VoxState::object_count`].
    pub fn object_count(&self) -> usize {
        self.state.object_count()
    }

    /// Forwards [`VoxState::effective_palette`].
    pub fn effective_palette<'a>(
        &'a self,
        object: &'a VoxObject,
    ) -> Result<VoxEffectivePalette<'a>> {
        self.state.effective_palette(object)
    }

    /// Forwards [`VoxState::iter_palettes`].
    pub fn iter_palettes(&self) -> impl Iterator<Item = (U32Id<BVoxPalette>, &VoxPalette)> + '_ {
        self.state.iter_palettes()
    }

    /// Forwards [`VoxState::palette`].
    pub fn palette(&self, id: U32Id<BVoxPalette>) -> Option<&VoxPalette> {
        self.state.palette(id)
    }

    /// Forwards [`VoxState::palette_count`].
    pub fn palette_count(&self) -> usize {
        self.state.palette_count()
    }

    /// Forwards [`VoxState::root_hierarchy_node_ids`].
    pub fn root_hierarchy_node_ids(&self) -> &[U32Id<BVoxHierarchyNode>] {
        self.state.root_hierarchy_node_ids()
    }

    /// Forwards [`VoxState::iter_value_pools`].
    pub fn iter_value_pools(
        &self,
    ) -> impl Iterator<Item = (U32Id<BVoxValuePool>, &VoxValuePool)> + '_ {
        self.state.iter_value_pools()
    }

    /// Forwards [`VoxState::value_pool`].
    pub fn value_pool(&self, id: U32Id<BVoxValuePool>) -> Option<&VoxValuePool> {
        self.state.value_pool(id)
    }

    /// Forwards [`VoxState::value_pool_count`].
    pub fn value_pool_count(&self) -> usize {
        self.state.value_pool_count()
    }

    /// The user extension.
    pub fn ext(&self) -> &T {
        &self.ext
    }

    /// The user extension, mutably.
    pub fn ext_mut(&mut self) -> &mut T {
        &mut self.ext
    }

    /// Compacts every id pool back to a contiguous `0..len` in listing order
    /// and rewrites every cross-reference to match, so a state edited by
    /// releases and moves numbers its entities the way a freshly loaded one
    /// does, keeping saves deterministic. Call it once before saving, not after
    /// each release or move.
    ///
    /// Returns the [`VoxGcRemap`] recording where each id moved, so any ids
    /// held outside the state can be translated to their compacted values. The
    /// ext sees the same remap through [`did_gc`](VoxExt::did_gc). Errors only
    /// if the ext does.
    pub fn gc(&mut self) -> Result<VoxGcRemap> {
        // Compact each value pool's values first, recording the value
        // relabelings by the value pool's pre-gc id so the palette pass below
        // can translate its cells before value-pool ids move.
        let value_pools_end = self.state.value_pools.ids().peek_next_fresh();

        let mut value_pool_value_remaps: IdVec<_, _> = (U32Id::MIN..value_pools_end)
            .into_id_range()
            .map(|_| IdRemap::default())
            .collect();

        for (value_pool_id, value_pool) in self.state.value_pools.iter_mut() {
            value_pool_value_remaps[value_pool_id.to_usize_id()] = value_pool.gc_values();
        }

        // Compact the shared value-pool store, then relabel every palette
        // property's value pool, so the value-pool ids are settled before
        // palettes are compacted. Value-pool ids follow the listing: a value
        // pool moved before gc is renumbered here, and every property's
        // value-pool id is rewritten to match.
        let value_pool_remap = self.state.value_pools.gc();

        // Compact each palette's own id pools, so the material relabelings are
        // ready when object samples are translated below. Because they are
        // indexed by old palette id, the column covers the palette id pool's
        // whole id space. Cells translate through the value relabelings first,
        // while each property still names its value pool's pre-gc id.
        let palettes_end = self.state.palettes.ids().peek_next_fresh();

        let mut material_remaps: IdVec<_, _> = (U32Id::MIN..palettes_end)
            .into_id_range()
            .map(|_| IdRemap::default())
            .collect();

        let mut property_remaps: IdVec<_, _> = (U32Id::MIN..palettes_end)
            .into_id_range()
            .map(|_| IdRemap::default())
            .collect();

        for (palette_id, palette) in self.state.palettes.iter_mut() {
            palette.relabel_value_pool_values(&value_pool_value_remaps);

            palette.relabel_value_pools(|value_pool_id| {
                value_pool_remap
                    .new_id(value_pool_id)
                    .expect("a property names a live value pool in a valid state")
            });

            let (property_remap, material_remap) = palette.gc();
            property_remaps[palette_id.to_usize_id()] = property_remap;
            material_remaps[palette_id.to_usize_id()] = material_remap;
        }

        // Compact the palette id pool.
        let palette_remap = self.state.palettes.gc();

        // Rewrite each object's palette references and sample cells, then
        // compact its own layer id pool.
        for (_, object) in self.state.objects.iter_mut() {
            object.gc(&palette_remap, &material_remaps);
        }

        // Compact the object id pool.
        let object_remap = self.state.objects.gc();

        // Compact the node id pool, then translate child links and roots, which
        // point at the relabeled nodes and objects.
        let node_remap = self.state.hierarchy_nodes.gc();

        for (_, node) in self.state.hierarchy_nodes.iter_mut() {
            match &mut node.kind {
                VoxHierarchyNodeKind::Node {
                    child_node_ids,
                    child_object_ids,
                } => {
                    for child_id in child_node_ids {
                        *child_id = node_remap
                            .new_id(*child_id)
                            .expect("a child node is live in a valid state");
                    }

                    for object_id in child_object_ids {
                        *object_id = object_remap
                            .new_id(*object_id)
                            .expect("a child object is live in a valid state");
                    }
                }

                VoxHierarchyNodeKind::Flipbook { frame_ids, .. } => {
                    for object_id in frame_ids {
                        *object_id = object_remap
                            .new_id(*object_id)
                            .expect("a frame is live in a valid state");
                    }
                }
            }
        }

        for root_id in &mut self.state.root_hierarchy_node_ids {
            *root_id = node_remap
                .new_id(*root_id)
                .expect("a root is live in a valid state");
        }

        // Compact the clip id pool, then translate each track's target. A
        // palette's material and property relabelings are indexed by its old
        // id, so they apply before the track's palette id moves.
        let clip_remap = self.state.clips.gc();

        for (_, clip) in self.state.clips.iter_mut() {
            for track in &mut clip.rigid_tracks {
                track.node_id = node_remap
                    .new_id(track.node_id)
                    .expect("a track drives a live node in a valid state");
            }

            for track in &mut clip.flipbook_tracks {
                track.node_id = node_remap
                    .new_id(track.node_id)
                    .expect("a track drives a live node in a valid state");
            }

            for track in &mut clip.palette_tracks {
                let old_palette_id = track.palette_id.to_usize_id();

                track.material_id = material_remaps[old_palette_id]
                    .new_id(track.material_id)
                    .expect("a track drives a live material in a valid state");

                track.property_id = property_remaps[old_palette_id]
                    .new_id(track.property_id)
                    .expect("a track drives a live property in a valid state");

                track.palette_id = palette_remap
                    .new_id(track.palette_id)
                    .expect("a track names a live palette in a valid state");
            }
        }

        let remap = VoxGcRemap {
            value_pools: value_pool_remap,
            value_pool_values: value_pool_value_remaps,
            objects: object_remap,
            palettes: palette_remap,
            hierarchy_nodes: node_remap,
            materials: material_remaps,
            properties: property_remaps,
            clips: clip_remap,
        };
        self.ext.did_gc(&self.state, &remap)?;
        Ok(remap)
    }

    /// Retains a clip at the end of the listing, returning its id. Errors,
    /// changing nothing, if a track drives a target that is not one of this
    /// state's, shares its target with another track, or holds keys or a curve
    /// between them that do not fit what it drives.
    pub fn retain_clip(&mut self, clip: VoxClip) -> Result<U32Id<BVoxClip>> {
        check_clip(&self.state, &clip)?;

        let clip_id = self.state.clips.retain(clip);

        self.ext.clip_did_retain(&self.state, clip_id)?;

        Ok(clip_id)
    }

    /// Releases clip `id`. Leaves a hole until [`gc`](Self::gc) renumbers.
    /// Errors, changing nothing, if `id` is not one of this state's clips.
    pub fn release_clip(&mut self, id: U32Id<BVoxClip>) -> Result<()> {
        if self.clip(id).is_none() {
            return Err(Error::UnknownClip { clip_id: id });
        }

        self.ext.clip_will_release(&self.state, id)?;

        self.state
            .clips
            .release_stable(id)
            .expect("a checked clip id is retained");

        Ok(())
    }

    /// Releases `track` from clip `clip_id`. Later tracks in the same list
    /// move down one index. Errors, changing nothing, if `clip_id` is not one
    /// of this state's clips or the clip has no such track.
    pub fn release_clip_track(
        &mut self,
        clip_id: U32Id<BVoxClip>,
        track: VoxTrackIndex,
    ) -> Result<()> {
        let Some(clip) = self.state.clips.get_mut(clip_id) else {
            return Err(Error::UnknownClip { clip_id });
        };

        match track {
            VoxTrackIndex::Rigid(index) if index < clip.rigid_tracks.len() => {
                clip.rigid_tracks.remove(index);
            }

            VoxTrackIndex::Flipbook(index) if index < clip.flipbook_tracks.len() => {
                clip.flipbook_tracks.remove(index);
            }

            VoxTrackIndex::Palette(index) if index < clip.palette_tracks.len() => {
                clip.palette_tracks.remove(index);
            }

            _ => return Err(Error::UnknownTrack { clip_id, track }),
        }

        Ok(())
    }

    /// Retains a hierarchy node at the end of the listing, returning its id.
    /// The node's id is fresh to every existing child list, so a node whose
    /// children are already live can never close a cycle. For a batch whose
    /// nodes reference each other, use
    /// [`retain_hierarchy_nodes`](Self::retain_hierarchy_nodes). Errors,
    /// changing nothing, if:
    ///
    /// 1. a child node or child object is not one of this state's
    /// 2. a child repeats
    /// 3. the transform is malformed
    pub fn retain_hierarchy_node(
        &mut self,
        node: VoxHierarchyNode,
    ) -> Result<U32Id<BVoxHierarchyNode>> {
        self.state.check_inserted_node(&node, 0, &HashSet::new())?;

        let node_id = self.state.hierarchy_nodes.retain(node);

        self.ext.hierarchy_node_did_retain(&self.state, node_id)?;

        Ok(node_id)
    }

    /// Retains a batch of hierarchy nodes at the end of the listing, assigning
    /// ids in listing order and returning them. A node's children may reference
    /// any already-live node or any node in the batch by the id it will take,
    /// so a listing with forward references loads in one call. Errors, changing
    /// nothing, if:
    ///
    /// 1. a child resolves to neither
    /// 2. a child repeats within a node
    /// 3. a transform is malformed
    /// 4. the batch's `child_node_ids` edges form a cycle
    pub fn retain_hierarchy_nodes(
        &mut self,
        nodes: Vec<VoxHierarchyNode>,
    ) -> Result<Vec<U32Id<BVoxHierarchyNode>>> {
        // The ids the batch will take, named before any of it is inserted so
        // every check runs before any mutation.
        let prospective_ids: Vec<U32Id<BVoxHierarchyNode>> = (0..nodes.len())
            .map(|index| self.state.hierarchy_nodes.ids().peek_nth(index))
            .collect();

        let batch_ids: HashSet<U32Id<BVoxHierarchyNode>> =
            prospective_ids.iter().copied().collect();

        for (node_index, node) in nodes.iter().enumerate() {
            self.state
                .check_inserted_node(node, node_index, &batch_ids)?;
        }

        // An edge leaving the batch lands on an already-live node, whose
        // children are frozen and reference only other live nodes, so it can
        // never lead back in. Only the batch-internal edges can cycle.
        let index_of: HashMap<U32Id<BVoxHierarchyNode>, usize> = prospective_ids
            .iter()
            .enumerate()
            .map(|(node_index, &node_id)| (node_id, node_index))
            .collect();

        let children: Vec<&[U32Id<BVoxHierarchyNode>]> =
            nodes.iter().map(|node| node.child_node_ids()).collect();

        if let Some(node_index) = first_cycle_node_index(&children, &index_of) {
            return Err(Error::InsertedCycle { index: node_index });
        }

        let ids: Vec<U32Id<BVoxHierarchyNode>> = nodes
            .into_iter()
            .map(|node| self.state.hierarchy_nodes.retain(node))
            .collect();

        debug_assert_eq!(
            ids, prospective_ids,
            "the id pool assigned the predicted ids"
        );

        for &node_id in &ids {
            self.ext.hierarchy_node_did_retain(&self.state, node_id)?;
        }

        Ok(ids)
    }

    /// Releases hierarchy node `id`. Leaves a hole until [`gc`](Self::gc)
    /// renumbers. Errors, changing nothing, if:
    ///
    /// 1. `id` is not one of this state's nodes
    /// 2. a node still lists it as a child or the roots still list it; release
    ///    the parents first and drop it from the roots with
    ///    [`set_root_hierarchy_node_ids`](Self::set_root_hierarchy_node_ids)
    /// 3. a track still drives it; release those clips first with
    ///    [`release_clip`](Self::release_clip)
    pub fn release_hierarchy_node(&mut self, id: U32Id<BVoxHierarchyNode>) -> Result<()> {
        if self.hierarchy_node(id).is_none() {
            return Err(Error::UnknownHierarchyNode { node_id: id });
        }

        let parent_ids: Vec<_> = self
            .iter_hierarchy_nodes()
            .filter(|(_, node)| node.child_node_ids().contains(&id))
            .map(|(node_id, _)| node_id)
            .collect();

        let root = self.state.root_hierarchy_node_ids.contains(&id);
        if !parent_ids.is_empty() || root {
            return Err(Error::HierarchyNodeInUse {
                node_id: id,
                parent_ids,
                root,
            });
        }

        let clip_ids = self.clip_ids_driving_hierarchy_node(id);

        if !clip_ids.is_empty() {
            return Err(Error::HierarchyNodeAnimated {
                node_id: id,
                clip_ids,
            });
        }

        self.ext.hierarchy_node_will_release(&self.state, id)?;

        self.state
            .hierarchy_nodes
            .release_stable(id)
            .expect("a checked node id is retained");

        Ok(())
    }

    /// Sets the name of hierarchy node `id`. Errors, changing nothing, if `id`
    /// is not one of this state's nodes.
    pub fn set_hierarchy_node_name(
        &mut self,
        id: U32Id<BVoxHierarchyNode>,
        name: String,
    ) -> Result<()> {
        let Some(node) = self.state.hierarchy_nodes.get_mut(id) else {
            return Err(Error::UnknownHierarchyNode { node_id: id });
        };

        let old_name = mem::replace(&mut node.name, name);

        self.ext
            .hierarchy_node_name_did_set(&self.state, id, &old_name)
    }

    /// Sets the transform of hierarchy node `id`. Errors, changing nothing,
    /// if `id` is not one of this state's nodes or `transform` is malformed.
    pub fn set_hierarchy_node_transform(
        &mut self,
        id: U32Id<BVoxHierarchyNode>,
        transform: TyTransformF64,
    ) -> Result<()> {
        let Some(node) = self.state.hierarchy_nodes.get_mut(id) else {
            return Err(Error::UnknownHierarchyNode { node_id: id });
        };

        check_node_transform(id, &transform)?;

        let old_transform = mem::replace(&mut node.transform, transform);

        self.ext
            .hierarchy_node_transform_did_set(&self.state, id, old_transform)
    }

    /// Sets the child nodes and child objects of hierarchy node `id`, keeping
    /// its id, its listing position, its parents, and its place in the roots.
    /// Errors, changing nothing, if:
    ///
    /// 1. `id` is not one of this state's nodes
    /// 2. `id` is a flipbook
    /// 3. a child node or child object is not one of this state's
    /// 4. a child repeats
    /// 5. a child node reaches `id` through `child_node_ids`, closing a cycle
    pub fn set_hierarchy_node_children(
        &mut self,
        id: U32Id<BVoxHierarchyNode>,
        child_node_ids: Vec<U32Id<BVoxHierarchyNode>>,
        child_object_ids: Vec<U32Id<BVoxObject>>,
    ) -> Result<()> {
        let Some(node) = self.hierarchy_node(id) else {
            return Err(Error::UnknownHierarchyNode { node_id: id });
        };

        if let VoxHierarchyNodeKind::Flipbook { .. } = node.kind {
            return Err(Error::FlipbookNode { node_id: id });
        }

        self.state
            .check_node_children(id, &child_node_ids, &child_object_ids)?;

        if self.state.reaches_hierarchy_node(&child_node_ids, id) {
            return Err(Error::Cycle { node_id: id });
        }

        let node = self
            .state
            .hierarchy_nodes
            .get_mut(id)
            .expect("a checked node id is retained");

        let VoxHierarchyNodeKind::Node {
            child_node_ids: old_child_node_ids,
            child_object_ids: old_child_object_ids,
        } = mem::replace(
            &mut node.kind,
            VoxHierarchyNodeKind::Node {
                child_node_ids,
                child_object_ids,
            },
        )
        else {
            unreachable!("a checked node is not a flipbook");
        };

        self.ext.hierarchy_node_children_did_set(
            &self.state,
            id,
            &old_child_node_ids,
            &old_child_object_ids,
        )
    }

    /// Retains a layer referencing `palette_id` to object `object_id`, after
    /// its existing layers, and returns the layer's id. Errors, changing
    /// nothing, if:
    ///
    /// 1. `object_id` is not one of this state's
    /// 2. `palette_id` is not one of this state's
    /// 3. the object has live voxels, which need
    ///    [`retain_layer_filled`](Self::retain_layer_filled)
    pub fn retain_layer(
        &mut self,
        object_id: U32Id<BVoxObject>,
        palette_id: U32Id<BVoxPalette>,
    ) -> Result<U32Id<BVoxLayer>> {
        let Some(object) = self.state.objects.get_mut(object_id) else {
            return Err(Error::UnknownObject { object_id });
        };

        if !self.state.palettes.is_retained(palette_id) {
            return Err(Error::UnknownPalette { palette_id });
        }

        object.retain_layer(palette_id)
    }

    /// Retains a layer referencing `palette_id` to object `object_id`, after
    /// its existing layers, back-filling every voxel with `default_material_id`
    /// and returning the layer's id. Errors, changing nothing, if:
    ///
    /// 1. `object_id` is not one of this state's
    /// 2. `palette_id` is not one of this state's
    /// 3. `default_material_id` is not one of `palette_id`'s materials
    pub fn retain_layer_filled(
        &mut self,
        object_id: U32Id<BVoxObject>,
        palette_id: U32Id<BVoxPalette>,
        default_material_id: U32Id<BVoxMaterial>,
    ) -> Result<U32Id<BVoxLayer>> {
        let Some(object) = self.state.objects.get_mut(object_id) else {
            return Err(Error::UnknownObject { object_id });
        };

        let Some(palette) = self.state.palettes.get(palette_id) else {
            return Err(Error::UnknownPalette { palette_id });
        };

        if !palette.contains_material(default_material_id) {
            return Err(Error::UnknownMaterial {
                material_id: default_material_id,
            });
        }

        Ok(object.retain_layer_filled(palette_id, default_material_id))
    }

    /// Releases layer `layer_id` from object `object_id`, dropping its
    /// per-voxel sample column. Errors, changing nothing, if `object_id` is not
    /// one of this state's or `layer_id` is not one of the object's.
    pub fn release_layer(
        &mut self,
        object_id: U32Id<BVoxObject>,
        layer_id: U32Id<BVoxLayer>,
    ) -> Result<()> {
        let Some(object) = self.state.objects.get_mut(object_id) else {
            return Err(Error::UnknownObject { object_id });
        };

        object.release_layer(layer_id)
    }

    /// Moves layer `layer_id` of object `object_id` to position `index` in its
    /// layer order. Errors, changing nothing, if:
    ///
    /// 1. `object_id` is not one of this state's
    /// 2. `layer_id` is not one of the object's
    /// 3. `index` is at or past its layer count
    pub fn move_layer(
        &mut self,
        object_id: U32Id<BVoxObject>,
        layer_id: U32Id<BVoxLayer>,
        index: usize,
    ) -> Result<()> {
        let Some(object) = self.state.objects.get_mut(object_id) else {
            return Err(Error::UnknownObject { object_id });
        };

        object.move_layer(layer_id, index)
    }

    /// Retains a material with one value id per property, in property order, to
    /// palette `palette_id` and returns its id. Errors, changing nothing, if:
    ///
    /// 1. `palette_id` is not one of this state's
    /// 2. `value_ids` has the wrong length
    /// 3. a value id is not one of its property's value pool's
    pub fn retain_material(
        &mut self,
        palette_id: U32Id<BVoxPalette>,
        value_ids: Vec<U32Id<BVoxValuePoolValue>>,
    ) -> Result<U32Id<BVoxMaterial>> {
        let Some(palette) = self.state.palettes.get_mut(palette_id) else {
            return Err(Error::UnknownPalette { palette_id });
        };

        if value_ids.len() != palette.property_count() {
            return Err(Error::MaterialValueArity {
                values: value_ids.len(),
                properties: palette.property_count(),
            });
        }

        for ((_, property), &value_id) in palette.iter_properties().zip(&value_ids) {
            let value_pool = self
                .state
                .value_pools
                .get(property.value_pool_id)
                .expect("a property names a live value pool");

            if !value_pool.contains_value(value_id) {
                return Err(Error::UnknownValuePoolValue { value_id });
            }
        }

        let material_id = palette.retain_material(value_ids)?;

        self.ext
            .material_did_retain(&self.state, palette_id, material_id)?;

        Ok(material_id)
    }

    /// Releases `material_id` from `palette_id`. Errors, changing nothing,
    /// under the [`release_materials`](Self::release_materials) rules.
    pub fn release_material(
        &mut self,
        palette_id: U32Id<BVoxPalette>,
        material_id: U32Id<BVoxMaterial>,
    ) -> Result<()> {
        self.release_materials(palette_id, &HashSet::from([material_id]))
    }

    /// Releases every material of `material_ids` from `palette_id`. The whole
    /// batch checks in one pass over the voxels, so emptying a palette costs
    /// what releasing a single material does. Leaves holes until
    /// [`gc`](Self::gc) renumbers. Errors, changing nothing, if:
    ///
    /// 1. `palette_id` is not one of this state's palettes
    /// 2. a material id is not one of that palette's materials
    /// 3. a live voxel still samples one of the materials; repaint those
    ///    samples first with [`repaint_materials`](Self::repaint_materials)
    /// 4. a track still drives one of the materials; release those clips first
    ///    with [`release_clip`](Self::release_clip)
    pub fn release_materials(
        &mut self,
        palette_id: U32Id<BVoxPalette>,
        material_ids: &HashSet<U32Id<BVoxMaterial>>,
    ) -> Result<()> {
        let Some(palette_ref) = self.state.palettes.get(palette_id) else {
            return Err(Error::UnknownPalette { palette_id });
        };

        for &material_id in material_ids {
            if !palette_ref.contains_material(material_id) {
                return Err(Error::UnknownMaterial { material_id });
            }
        }

        // The doomed materials in listing order: the in-use error reports the
        // first listed offender, the ext sees them in that order, and the
        // release below walks them back to front.
        let doomed_ids: Vec<_> = palette_ref
            .iter_materials()
            .filter(|material_id| material_ids.contains(material_id))
            .collect();

        // The objects with a live voxel still sampling each doomed material, in
        // listing order. The outermost object loop lands an object's entries
        // consecutively, so the last-entry check dedups.
        let mut sampling_object_ids: HashMap<U32Id<BVoxMaterial>, Vec<U32Id<BVoxObject>>> =
            HashMap::new();

        for (object_id, object) in self.iter_objects() {
            for (layer_id, layer_palette_id) in object.iter_layers() {
                if layer_palette_id != palette_id {
                    continue;
                }

                let samples = object
                    .iter_live_samples(layer_id)
                    .expect("an iterated layer is one of the object's layers");

                for (_, material_id) in samples {
                    if !material_ids.contains(&material_id) {
                        continue;
                    }

                    let object_ids = sampling_object_ids.entry(material_id).or_default();
                    if object_ids.last() != Some(&object_id) {
                        object_ids.push(object_id);
                    }
                }
            }
        }

        for &material_id in &doomed_ids {
            if let Some(object_ids) = sampling_object_ids.remove(&material_id) {
                return Err(Error::MaterialInUse {
                    material_id,
                    object_ids,
                });
            }
        }

        for &material_id in &doomed_ids {
            let clip_ids = clip_ids_where(&self.state, |clip| {
                clip.palette_tracks
                    .iter()
                    .any(|track| track.palette_id == palette_id && track.material_id == material_id)
            });

            if !clip_ids.is_empty() {
                return Err(Error::MaterialAnimated {
                    material_id,
                    clip_ids,
                });
            }
        }

        self.ext
            .materials_will_release(&self.state, palette_id, &doomed_ids)?;

        let palette = self
            .state
            .palettes
            .get_mut(palette_id)
            .expect("a checked palette id is retained");

        // Back to front: a release shifts the materials listed after it, so
        // dropping the last one first leaves nothing to shift and keeps the
        // batch linear where front-to-back release is quadratic.
        for material_id in doomed_ids.into_iter().rev() {
            palette
                .release_material(material_id)
                .expect("a doomed material is one of the palette's materials");
        }

        Ok(())
    }

    /// Repaints, in every live voxel of every layer referencing `palette_id`,
    /// each sample keyed in `replacement_ids` onto the material it pairs with.
    /// The whole map substitutes in one simultaneous pass, so each sample
    /// repaints at most once even when a replacement is itself a key. Errors,
    /// changing nothing, if:
    ///
    /// 1. `palette_id` is not one of this state's palettes
    /// 2. a material id or a replacement id is not one of that palette's
    ///    materials
    pub fn repaint_materials(
        &mut self,
        palette_id: U32Id<BVoxPalette>,
        replacement_ids: &HashMap<U32Id<BVoxMaterial>, U32Id<BVoxMaterial>>,
    ) -> Result<()> {
        let Some(palette_ref) = self.state.palettes.get(palette_id) else {
            return Err(Error::UnknownPalette { palette_id });
        };

        for (&material_id, &replacement_id) in replacement_ids {
            for checked_material_id in [material_id, replacement_id] {
                if !palette_ref.contains_material(checked_material_id) {
                    return Err(Error::UnknownMaterial {
                        material_id: checked_material_id,
                    });
                }
            }
        }

        for (_, object) in self.state.objects.iter_mut() {
            object.repaint_materials(palette_id, replacement_ids);
        }

        self.ext
            .materials_did_repaint(&self.state, palette_id, replacement_ids)?;

        Ok(())
    }

    /// Points palette `palette_id`'s material `material_id` at `value_id` for
    /// property `property_id`. Errors, changing nothing, if:
    ///
    /// 1. `palette_id` is not one of this state's
    /// 2. `material_id` or `property_id` is not one of the palette's
    /// 3. `value_id` is not one of the property's value pool's values
    pub fn set_material_value(
        &mut self,
        palette_id: U32Id<BVoxPalette>,
        material_id: U32Id<BVoxMaterial>,
        property_id: U32Id<BVoxProperty>,
        value_id: U32Id<BVoxValuePoolValue>,
    ) -> Result<()> {
        let Some(palette) = self.state.palettes.get_mut(palette_id) else {
            return Err(Error::UnknownPalette { palette_id });
        };

        if !palette.contains_material(material_id) {
            return Err(Error::UnknownMaterial { material_id });
        }

        let Some(property) = palette.property(property_id) else {
            return Err(Error::UnknownProperty { property_id });
        };

        let value_pool = self
            .state
            .value_pools
            .get(property.value_pool_id)
            .expect("a property names a live value pool");

        if !value_pool.contains_value(value_id) {
            return Err(Error::UnknownValuePoolValue { value_id });
        }

        palette.set_value_id(material_id, property_id, value_id)
    }

    /// Retains an object at the end of the listing, returning its id. Errors,
    /// changing nothing, if a layer references a palette that is not one of
    /// this state's or a live voxel samples a material that is not one of its
    /// layer's palette's.
    pub fn retain_object(&mut self, object: VoxObject) -> Result<U32Id<BVoxObject>> {
        for (layer_id, palette_id) in object.iter_layers() {
            let Some(palette) = self.palette(palette_id) else {
                return Err(Error::LayerPaletteRef {
                    layer_id,
                    palette_id,
                });
            };

            let samples = object
                .iter_live_samples(layer_id)
                .expect("an iterated layer is one of the object's layers");

            for (voxel_id, material_id) in samples {
                if !palette.contains_material(material_id) {
                    return Err(Error::LayerSampleMaterial {
                        layer_id,
                        voxel_id,
                        material_id,
                    });
                }
            }
        }

        let object_id = self.state.objects.retain(object);

        self.ext.object_did_retain(&self.state, object_id)?;

        Ok(object_id)
    }

    /// Releases object `id`. Leaves a hole until [`gc`](Self::gc) renumbers for
    /// a deterministic save. Errors, changing nothing, if:
    ///
    /// 1. `id` is not one of this state's objects
    /// 2. a hierarchy node still places it, as a child object or a frame;
    ///    release those nodes first
    pub fn release_object(&mut self, id: U32Id<BVoxObject>) -> Result<()> {
        if self.object(id).is_none() {
            return Err(Error::UnknownObject { object_id: id });
        }

        let node_ids: Vec<_> = self
            .iter_hierarchy_nodes()
            .filter(|(_, node)| node.placed_object_ids().contains(&id))
            .map(|(node_id, _)| node_id)
            .collect();

        if !node_ids.is_empty() {
            return Err(Error::ObjectInUse {
                object_id: id,
                node_ids,
            });
        }

        self.ext.object_will_release(&self.state, id)?;

        self.state
            .objects
            .release_stable(id)
            .expect("a checked object id is retained");

        Ok(())
    }

    /// Moves object `id` to position `index` in the listing, shifting the
    /// objects between its old and new positions one slot. Errors, changing
    /// nothing, if `id` is not one of this state's objects or `index` is at or
    /// past [`object_count`](Self::object_count).
    pub fn move_object(&mut self, id: U32Id<BVoxObject>, index: usize) -> Result<()> {
        let Some(old_index) = self.state.objects.index_of(id) else {
            return Err(Error::UnknownObject { object_id: id });
        };

        check_move_index(index, self.state.objects.len())?;

        self.state.objects.move_to(id, index);

        self.ext.object_did_move(&self.state, id, old_index)
    }

    /// Sets the name of object `object_id`. Errors, changing nothing, if
    /// `object_id` is not one of this state's.
    pub fn set_object_name(&mut self, object_id: U32Id<BVoxObject>, name: String) -> Result<()> {
        let Some(object) = self.state.objects.get_mut(object_id) else {
            return Err(Error::UnknownObject { object_id });
        };

        let old_name = object.name().to_owned();

        object.set_name(name);

        self.ext
            .object_name_did_set(&self.state, object_id, &old_name)
    }

    /// Sets the grid origin of object `object_id`. Errors, changing nothing, if
    /// `object_id` is not one of this state's.
    pub fn set_object_origin(
        &mut self,
        object_id: U32Id<BVoxObject>,
        origin: TyVector3I32,
    ) -> Result<()> {
        let Some(object) = self.state.objects.get_mut(object_id) else {
            return Err(Error::UnknownObject { object_id });
        };

        let old_origin = object.origin();

        object.set_origin(origin);

        self.ext
            .object_origin_did_set(&self.state, object_id, old_origin)
    }

    /// Moves every live voxel of object `object_id` onto a grid of `bounds`
    /// through [`VoxObject::remap_voxels`], which renumbers the voxel ids.
    /// Errors, changing nothing, if `object_id` is not one of this state's or
    /// the remap errors.
    pub fn remap_object_voxels(
        &mut self,
        object_id: U32Id<BVoxObject>,
        bounds: TyVector3U32,
        position: impl Fn(TyVector3U32) -> TyVector3I32,
    ) -> Result<()> {
        let Some(object) = self.state.objects.get_mut(object_id) else {
            return Err(Error::UnknownObject { object_id });
        };

        let old_bounds = object.bounds();

        let voxel_ids = object.remap_voxels(bounds, position)?;

        self.ext
            .object_voxels_did_remap(&self.state, object_id, old_bounds, &voxel_ids)
    }

    /// Rebuilds the grid of object `object_id` at `bounds` through
    /// [`VoxObject::resample_voxels`], which renumbers the voxel ids. Errors,
    /// changing nothing, if `object_id` is not one of this state's or the
    /// resample errors.
    pub fn resample_object_voxels(
        &mut self,
        object_id: U32Id<BVoxObject>,
        bounds: TyVector3U32,
        source: impl Fn(TyVector3U32) -> Option<TyVector3U32>,
    ) -> Result<()> {
        let Some(object) = self.state.objects.get_mut(object_id) else {
            return Err(Error::UnknownObject { object_id });
        };

        let old_bounds = object.bounds();

        let old_voxel_ids = object.resample_voxels(bounds, source)?;

        self.ext
            .object_voxels_did_resample(&self.state, object_id, old_bounds, &old_voxel_ids)
    }

    /// Retains a shared palette at the end of the listing, returning its id.
    /// Errors, changing nothing, if:
    ///
    /// 1. a property names a value pool that is not one of this state's
    /// 2. a material draws a value that is not one of its property's value
    ///    pool's
    pub fn retain_palette(&mut self, palette: VoxPalette) -> Result<U32Id<BVoxPalette>> {
        for (property_id, property) in palette.iter_properties() {
            let Some(value_pool) = self.value_pool(property.value_pool_id) else {
                return Err(Error::PropertyValuePoolRef {
                    property_id,
                    value_pool_id: property.value_pool_id,
                });
            };

            for material_id in palette.iter_materials() {
                let value_id = palette
                    .value_id(material_id, property_id)
                    .expect("a material has a value id for every property");
                if !value_pool.contains_value(value_id) {
                    return Err(Error::MaterialValueRef {
                        property_id,
                        material_id,
                    });
                }
            }
        }

        let palette_id = self.state.palettes.retain(palette);

        self.ext.palette_did_retain(&self.state, palette_id)?;

        Ok(palette_id)
    }

    /// Releases palette `id`. Leaves a hole until [`gc`](Self::gc) renumbers.
    /// Errors, changing nothing, if:
    ///
    /// 1. `id` is not one of this state's palettes
    /// 2. an object layer still references it; release those layers first with
    ///    [`release_layer`](Self::release_layer)
    /// 3. a track still drives one of its materials; release those clips first
    ///    with [`release_clip`](Self::release_clip)
    pub fn release_palette(&mut self, id: U32Id<BVoxPalette>) -> Result<()> {
        if self.palette(id).is_none() {
            return Err(Error::UnknownPalette { palette_id: id });
        }

        let object_ids: Vec<_> = self
            .iter_objects()
            .filter(|(_, object)| object.iter_layers().any(|(_, palette_id)| palette_id == id))
            .map(|(object_id, _)| object_id)
            .collect();

        if !object_ids.is_empty() {
            return Err(Error::PaletteInUse {
                palette_id: id,
                object_ids,
            });
        }

        let clip_ids = self.clip_ids_driving_palette(id);

        if !clip_ids.is_empty() {
            return Err(Error::PaletteAnimated {
                palette_id: id,
                clip_ids,
            });
        }

        self.ext.palette_will_release(&self.state, id)?;

        self.state
            .palettes
            .release_stable(id)
            .expect("a checked palette id is retained");

        Ok(())
    }

    /// Moves palette `id` to position `index` in the listing, shifting the
    /// palettes between its old and new positions one slot. Errors, changing
    /// nothing, if `id` is not one of this state's palettes or `index` is at or
    /// past [`palette_count`](Self::palette_count).
    pub fn move_palette(&mut self, id: U32Id<BVoxPalette>, index: usize) -> Result<()> {
        if self.palette(id).is_none() {
            return Err(Error::UnknownPalette { palette_id: id });
        }

        check_move_index(index, self.state.palettes.len())?;

        self.state.palettes.move_to(id, index);

        Ok(())
    }

    /// Retains a property named `name` on `value_pool_id` to palette
    /// `palette_id` and returns the property's id. Errors, changing nothing,
    /// if:
    ///
    /// 1. `palette_id` is not one of this state's
    /// 2. `value_pool_id` is not one of this state's
    /// 3. the palette already has a property named `name`
    /// 4. the palette has materials, which need
    ///    [`retain_property_filled`](Self::retain_property_filled)
    pub fn retain_property(
        &mut self,
        palette_id: U32Id<BVoxPalette>,
        name: String,
        value_pool_id: U32Id<BVoxValuePool>,
    ) -> Result<U32Id<BVoxProperty>> {
        let Some(palette) = self.state.palettes.get_mut(palette_id) else {
            return Err(Error::UnknownPalette { palette_id });
        };

        if !self.state.value_pools.is_retained(value_pool_id) {
            return Err(Error::UnknownValuePool { value_pool_id });
        }

        palette.retain_property(name, value_pool_id)
    }

    /// Retains a property named `name` on `value_pool_id` to palette
    /// `palette_id`, back-filling its existing materials with
    /// `default_value_id`, and returns the property's id. Errors, changing
    /// nothing, if:
    ///
    /// 1. `palette_id` is not one of this state's
    /// 2. `value_pool_id` is not one of this state's
    /// 3. `default_value_id` is not one of `value_pool_id`'s values
    /// 4. the palette already has a property named `name`
    pub fn retain_property_filled(
        &mut self,
        palette_id: U32Id<BVoxPalette>,
        name: String,
        value_pool_id: U32Id<BVoxValuePool>,
        default_value_id: U32Id<BVoxValuePoolValue>,
    ) -> Result<U32Id<BVoxProperty>> {
        let Some(palette) = self.state.palettes.get_mut(palette_id) else {
            return Err(Error::UnknownPalette { palette_id });
        };

        let Some(value_pool) = self.state.value_pools.get(value_pool_id) else {
            return Err(Error::UnknownValuePool { value_pool_id });
        };

        if !value_pool.contains_value(default_value_id) {
            return Err(Error::UnknownValuePoolValue {
                value_id: default_value_id,
            });
        }

        palette.retain_property_filled(name, value_pool_id, default_value_id)
    }

    /// Releases property `property_id` from palette `palette_id`. Errors,
    /// changing nothing, if:
    ///
    /// 1. `palette_id` is not one of this state's
    /// 2. `property_id` is not one of the palette's
    /// 3. a track still drives the property; release those clips first with
    ///    [`release_clip`](Self::release_clip)
    pub fn release_property(
        &mut self,
        palette_id: U32Id<BVoxPalette>,
        property_id: U32Id<BVoxProperty>,
    ) -> Result<()> {
        let clip_ids = clip_ids_where(&self.state, |clip| {
            clip.palette_tracks
                .iter()
                .any(|track| track.palette_id == palette_id && track.property_id == property_id)
        });

        if !clip_ids.is_empty() {
            return Err(Error::PropertyAnimated {
                property_id,
                clip_ids,
            });
        }

        let Some(palette) = self.state.palettes.get_mut(palette_id) else {
            return Err(Error::UnknownPalette { palette_id });
        };

        palette.release_property(property_id)
    }

    /// Appends a root. Errors, changing nothing, if `root_id` is not one of
    /// this state's nodes or is already a root.
    pub fn push_root_hierarchy_node_id(&mut self, root_id: U32Id<BVoxHierarchyNode>) -> Result<()> {
        if self.hierarchy_node(root_id).is_none() {
            return Err(Error::Root { root_id });
        }

        if self.state.root_hierarchy_node_ids.contains(&root_id) {
            return Err(Error::DuplicateRoot { root_id });
        }

        let old_root_ids = self.state.root_hierarchy_node_ids.clone();
        self.state.root_hierarchy_node_ids.push(root_id);
        self.ext
            .root_hierarchy_node_ids_did_set(&self.state, &old_root_ids)
    }

    /// Replaces the scene's roots. Errors, changing nothing, if a root is not
    /// one of this state's nodes or repeats.
    pub fn set_root_hierarchy_node_ids(
        &mut self,
        root_ids: Vec<U32Id<BVoxHierarchyNode>>,
    ) -> Result<()> {
        let mut seen_ids = HashSet::with_capacity(root_ids.len());
        for &root_id in &root_ids {
            if self.hierarchy_node(root_id).is_none() {
                return Err(Error::Root { root_id });
            }

            if !seen_ids.insert(root_id) {
                return Err(Error::DuplicateRoot { root_id });
            }
        }

        let old_root_ids = mem::replace(&mut self.state.root_hierarchy_node_ids, root_ids);
        self.ext
            .root_hierarchy_node_ids_did_set(&self.state, &old_root_ids)
    }

    /// Retains a shared value pool at the end of the listing, returning its id.
    pub fn retain_value_pool(&mut self, value_pool: VoxValuePool) -> U32Id<BVoxValuePool> {
        self.state.value_pools.retain(value_pool)
    }

    /// Releases value pool `id`. Leaves a hole until [`gc`](Self::gc)
    /// renumbers. Errors, changing nothing, if:
    ///
    /// 1. `id` is not one of this state's value pools
    /// 2. a palette property still references it; release those properties
    ///    first with [`release_property`](Self::release_property)
    pub fn release_value_pool(&mut self, id: U32Id<BVoxValuePool>) -> Result<()> {
        if self.value_pool(id).is_none() {
            return Err(Error::UnknownValuePool { value_pool_id: id });
        }

        let palette_ids: Vec<_> = self
            .iter_palettes()
            .filter(|(_, palette)| {
                palette
                    .iter_properties()
                    .any(|(_, property)| property.value_pool_id == id)
            })
            .map(|(palette_id, _)| palette_id)
            .collect();

        if !palette_ids.is_empty() {
            return Err(Error::ValuePoolInUse {
                value_pool_id: id,
                palette_ids,
            });
        }

        self.state
            .value_pools
            .release_stable(id)
            .expect("a checked value pool id is retained");

        Ok(())
    }

    /// Appends a `bool` value to value pool `value_pool_id` and returns its id.
    /// Errors, changing nothing, if `value_pool_id` is not one of this state's
    /// value pools or under the [`VoxValuePool::retain_boolean_value`] rules.
    pub fn retain_boolean_value(
        &mut self,
        value_pool_id: U32Id<BVoxValuePool>,
        value: bool,
    ) -> Result<U32Id<BVoxValuePoolValue>> {
        self.value_pool_mut(value_pool_id)?
            .retain_boolean_value(value)
    }

    /// Appends a `float` value to value pool `value_pool_id` and returns its
    /// id. Errors, changing nothing, if `value_pool_id` is not one of this
    /// state's value pools or under the [`VoxValuePool::retain_float_value`]
    /// rules.
    pub fn retain_float_value(
        &mut self,
        value_pool_id: U32Id<BVoxValuePool>,
        value: f64,
    ) -> Result<U32Id<BVoxValuePoolValue>> {
        self.value_pool_mut(value_pool_id)?
            .retain_float_value(value)
    }

    /// Appends an `int` value to value pool `value_pool_id` and returns its id.
    /// Errors, changing nothing, if `value_pool_id` is not one of this state's
    /// value pools or under the [`VoxValuePool::retain_int_value`] rules.
    pub fn retain_int_value(
        &mut self,
        value_pool_id: U32Id<BVoxValuePool>,
        value: i64,
    ) -> Result<U32Id<BVoxValuePoolValue>> {
        self.value_pool_mut(value_pool_id)?.retain_int_value(value)
    }

    /// Appends a `json` value to value pool `value_pool_id` and returns its id.
    /// Errors, changing nothing, if `value_pool_id` is not one of this state's
    /// value pools or under the [`VoxValuePool::retain_json_value`] rules.
    pub fn retain_json_value(
        &mut self,
        value_pool_id: U32Id<BVoxValuePool>,
        value: VoxValue,
    ) -> Result<U32Id<BVoxValuePoolValue>> {
        self.value_pool_mut(value_pool_id)?.retain_json_value(value)
    }

    /// Appends a `string` value to value pool `value_pool_id` and returns its
    /// id. Errors, changing nothing, if `value_pool_id` is not one of this
    /// state's value pools or under the [`VoxValuePool::retain_string_value`]
    /// rules.
    pub fn retain_string_value(
        &mut self,
        value_pool_id: U32Id<BVoxValuePool>,
        value: String,
    ) -> Result<U32Id<BVoxValuePoolValue>> {
        self.value_pool_mut(value_pool_id)?
            .retain_string_value(value)
    }

    /// Appends a `vec-2-float` value to value pool `value_pool_id` and returns
    /// its id. Errors, changing nothing, if `value_pool_id` is not one of this
    /// state's value pools or under the
    /// [`VoxValuePool::retain_vec_2_float_value`] rules.
    pub fn retain_vec_2_float_value(
        &mut self,
        value_pool_id: U32Id<BVoxValuePool>,
        value: [f64; 2],
    ) -> Result<U32Id<BVoxValuePoolValue>> {
        self.value_pool_mut(value_pool_id)?
            .retain_vec_2_float_value(value)
    }

    /// Appends a `vec-2-int` value to value pool `value_pool_id` and returns
    /// its id. Errors, changing nothing, if `value_pool_id` is not one of this
    /// state's value pools or under the
    /// [`VoxValuePool::retain_vec_2_int_value`] rules.
    pub fn retain_vec_2_int_value(
        &mut self,
        value_pool_id: U32Id<BVoxValuePool>,
        value: [i64; 2],
    ) -> Result<U32Id<BVoxValuePoolValue>> {
        self.value_pool_mut(value_pool_id)?
            .retain_vec_2_int_value(value)
    }

    /// Appends a `vec-3-float` value to value pool `value_pool_id` and returns
    /// its id. Errors, changing nothing, if `value_pool_id` is not one of this
    /// state's value pools or under the
    /// [`VoxValuePool::retain_vec_3_float_value`] rules.
    pub fn retain_vec_3_float_value(
        &mut self,
        value_pool_id: U32Id<BVoxValuePool>,
        value: [f64; 3],
    ) -> Result<U32Id<BVoxValuePoolValue>> {
        self.value_pool_mut(value_pool_id)?
            .retain_vec_3_float_value(value)
    }

    /// Appends a `vec-3-int` value to value pool `value_pool_id` and returns
    /// its id. Errors, changing nothing, if `value_pool_id` is not one of this
    /// state's value pools or under the
    /// [`VoxValuePool::retain_vec_3_int_value`] rules.
    pub fn retain_vec_3_int_value(
        &mut self,
        value_pool_id: U32Id<BVoxValuePool>,
        value: [i64; 3],
    ) -> Result<U32Id<BVoxValuePoolValue>> {
        self.value_pool_mut(value_pool_id)?
            .retain_vec_3_int_value(value)
    }

    /// Appends a `vec-4-float` value to value pool `value_pool_id` and returns
    /// its id. Errors, changing nothing, if `value_pool_id` is not one of this
    /// state's value pools or under the
    /// [`VoxValuePool::retain_vec_4_float_value`] rules.
    pub fn retain_vec_4_float_value(
        &mut self,
        value_pool_id: U32Id<BVoxValuePool>,
        value: [f64; 4],
    ) -> Result<U32Id<BVoxValuePoolValue>> {
        self.value_pool_mut(value_pool_id)?
            .retain_vec_4_float_value(value)
    }

    /// Appends a `vec-4-int` value to value pool `value_pool_id` and returns
    /// its id. Errors, changing nothing, if `value_pool_id` is not one of this
    /// state's value pools or under the
    /// [`VoxValuePool::retain_vec_4_int_value`] rules.
    pub fn retain_vec_4_int_value(
        &mut self,
        value_pool_id: U32Id<BVoxValuePool>,
        value: [i64; 4],
    ) -> Result<U32Id<BVoxValuePoolValue>> {
        self.value_pool_mut(value_pool_id)?
            .retain_vec_4_int_value(value)
    }

    /// Sets value `value_id` of `bool` value pool `value_pool_id` to
    /// `value`, keeping its id, so every palette cell drawing it draws
    /// `value`. Errors, changing nothing, if `value_pool_id` is not one of
    /// this state's value pools or under the
    /// [`VoxValuePool::set_boolean_value`] rules.
    pub fn set_boolean_value(
        &mut self,
        value_pool_id: U32Id<BVoxValuePool>,
        value_id: U32Id<BVoxValuePoolValue>,
        value: bool,
    ) -> Result<()> {
        self.value_pool_mut(value_pool_id)?
            .set_boolean_value(value_id, value)
    }

    /// Sets value `value_id` of `float` value pool `value_pool_id` to
    /// `value`, keeping its id, so every palette cell drawing it draws
    /// `value`. Errors, changing nothing, if `value_pool_id` is not one of
    /// this state's value pools or under the
    /// [`VoxValuePool::set_float_value`] rules.
    pub fn set_float_value(
        &mut self,
        value_pool_id: U32Id<BVoxValuePool>,
        value_id: U32Id<BVoxValuePoolValue>,
        value: f64,
    ) -> Result<()> {
        self.value_pool_mut(value_pool_id)?
            .set_float_value(value_id, value)
    }

    /// Sets value `value_id` of `int` value pool `value_pool_id` to
    /// `value`, keeping its id, so every palette cell drawing it draws
    /// `value`. Errors, changing nothing, if `value_pool_id` is not one of
    /// this state's value pools or under the
    /// [`VoxValuePool::set_int_value`] rules.
    pub fn set_int_value(
        &mut self,
        value_pool_id: U32Id<BVoxValuePool>,
        value_id: U32Id<BVoxValuePoolValue>,
        value: i64,
    ) -> Result<()> {
        self.value_pool_mut(value_pool_id)?
            .set_int_value(value_id, value)
    }

    /// Sets value `value_id` of `json` value pool `value_pool_id` to
    /// `value`, keeping its id, so every palette cell drawing it draws
    /// `value`. Errors, changing nothing, if `value_pool_id` is not one of
    /// this state's value pools or under the
    /// [`VoxValuePool::set_json_value`] rules.
    pub fn set_json_value(
        &mut self,
        value_pool_id: U32Id<BVoxValuePool>,
        value_id: U32Id<BVoxValuePoolValue>,
        value: VoxValue,
    ) -> Result<()> {
        self.value_pool_mut(value_pool_id)?
            .set_json_value(value_id, value)
    }

    /// Sets value `value_id` of `string` value pool `value_pool_id` to
    /// `value`, keeping its id, so every palette cell drawing it draws
    /// `value`. Errors, changing nothing, if `value_pool_id` is not one of
    /// this state's value pools or under the
    /// [`VoxValuePool::set_string_value`] rules.
    pub fn set_string_value(
        &mut self,
        value_pool_id: U32Id<BVoxValuePool>,
        value_id: U32Id<BVoxValuePoolValue>,
        value: String,
    ) -> Result<()> {
        self.value_pool_mut(value_pool_id)?
            .set_string_value(value_id, value)
    }

    /// Sets value `value_id` of `vec-2-float` value pool `value_pool_id` to
    /// `value`, keeping its id, so every palette cell drawing it draws
    /// `value`. Errors, changing nothing, if `value_pool_id` is not one of
    /// this state's value pools or under the
    /// [`VoxValuePool::set_vec_2_float_value`] rules.
    pub fn set_vec_2_float_value(
        &mut self,
        value_pool_id: U32Id<BVoxValuePool>,
        value_id: U32Id<BVoxValuePoolValue>,
        value: [f64; 2],
    ) -> Result<()> {
        self.value_pool_mut(value_pool_id)?
            .set_vec_2_float_value(value_id, value)
    }

    /// Sets value `value_id` of `vec-2-int` value pool `value_pool_id` to
    /// `value`, keeping its id, so every palette cell drawing it draws
    /// `value`. Errors, changing nothing, if `value_pool_id` is not one of
    /// this state's value pools or under the
    /// [`VoxValuePool::set_vec_2_int_value`] rules.
    pub fn set_vec_2_int_value(
        &mut self,
        value_pool_id: U32Id<BVoxValuePool>,
        value_id: U32Id<BVoxValuePoolValue>,
        value: [i64; 2],
    ) -> Result<()> {
        self.value_pool_mut(value_pool_id)?
            .set_vec_2_int_value(value_id, value)
    }

    /// Sets value `value_id` of `vec-3-float` value pool `value_pool_id` to
    /// `value`, keeping its id, so every palette cell drawing it draws
    /// `value`. Errors, changing nothing, if `value_pool_id` is not one of
    /// this state's value pools or under the
    /// [`VoxValuePool::set_vec_3_float_value`] rules.
    pub fn set_vec_3_float_value(
        &mut self,
        value_pool_id: U32Id<BVoxValuePool>,
        value_id: U32Id<BVoxValuePoolValue>,
        value: [f64; 3],
    ) -> Result<()> {
        self.value_pool_mut(value_pool_id)?
            .set_vec_3_float_value(value_id, value)
    }

    /// Sets value `value_id` of `vec-3-int` value pool `value_pool_id` to
    /// `value`, keeping its id, so every palette cell drawing it draws
    /// `value`. Errors, changing nothing, if `value_pool_id` is not one of
    /// this state's value pools or under the
    /// [`VoxValuePool::set_vec_3_int_value`] rules.
    pub fn set_vec_3_int_value(
        &mut self,
        value_pool_id: U32Id<BVoxValuePool>,
        value_id: U32Id<BVoxValuePoolValue>,
        value: [i64; 3],
    ) -> Result<()> {
        self.value_pool_mut(value_pool_id)?
            .set_vec_3_int_value(value_id, value)
    }

    /// Sets value `value_id` of `vec-4-float` value pool `value_pool_id` to
    /// `value`, keeping its id, so every palette cell drawing it draws
    /// `value`. Errors, changing nothing, if `value_pool_id` is not one of
    /// this state's value pools or under the
    /// [`VoxValuePool::set_vec_4_float_value`] rules.
    pub fn set_vec_4_float_value(
        &mut self,
        value_pool_id: U32Id<BVoxValuePool>,
        value_id: U32Id<BVoxValuePoolValue>,
        value: [f64; 4],
    ) -> Result<()> {
        self.value_pool_mut(value_pool_id)?
            .set_vec_4_float_value(value_id, value)
    }

    /// Sets value `value_id` of `vec-4-int` value pool `value_pool_id` to
    /// `value`, keeping its id, so every palette cell drawing it draws
    /// `value`. Errors, changing nothing, if `value_pool_id` is not one of
    /// this state's value pools or under the
    /// [`VoxValuePool::set_vec_4_int_value`] rules.
    pub fn set_vec_4_int_value(
        &mut self,
        value_pool_id: U32Id<BVoxValuePool>,
        value_id: U32Id<BVoxValuePoolValue>,
        value: [i64; 4],
    ) -> Result<()> {
        self.value_pool_mut(value_pool_id)?
            .set_vec_4_int_value(value_id, value)
    }

    /// Value pool `id`, for an append or a set. Errors if `id` is not one of
    /// this state's value pools.
    fn value_pool_mut(&mut self, id: U32Id<BVoxValuePool>) -> Result<&mut VoxValuePool> {
        self.state
            .value_pools
            .get_mut(id)
            .ok_or(Error::UnknownValuePool { value_pool_id: id })
    }

    /// Releases `value_id` from `value_pool_id`. Leaves a hole until
    /// [`gc`](Self::gc) renumbers. Errors, changing nothing, if:
    ///
    /// 1. `value_pool_id` is not one of this state's value pools
    /// 2. `value_id` is not one of that value pool's values
    /// 3. a palette cell still draws the value; repoint those cells first with
    ///    [`repoint_value_pool_value`](Self::repoint_value_pool_value)
    pub fn release_value_pool_value(
        &mut self,
        value_pool_id: U32Id<BVoxValuePool>,
        value_id: U32Id<BVoxValuePoolValue>,
    ) -> Result<()> {
        let Some(value_pool) = self.value_pool(value_pool_id) else {
            return Err(Error::UnknownValuePool { value_pool_id });
        };

        if !value_pool.contains_value(value_id) {
            return Err(Error::UnknownValuePoolValue { value_id });
        }

        let palette_ids: Vec<_> = self
            .iter_palettes()
            .filter(|(_, palette)| {
                palette.iter_properties().any(|(property_id, property)| {
                    property.value_pool_id == value_pool_id
                        && palette.iter_materials().any(|material_id| {
                            palette.value_id(material_id, property_id) == Some(value_id)
                        })
                })
            })
            .map(|(palette_id, _)| palette_id)
            .collect();

        if !palette_ids.is_empty() {
            return Err(Error::ValuePoolValueInUse {
                value_id,
                palette_ids,
            });
        }

        let value_pool = self
            .state
            .value_pools
            .get_mut(value_pool_id)
            .expect("a checked value pool id is retained");

        value_pool
            .release_value_stable(value_id)
            .expect("a checked value id is one of the value pool's values");

        Ok(())
    }

    /// Repoints every palette cell drawing `value_id` of `value_pool_id` onto
    /// `replacement_id`. Errors, changing nothing, if:
    ///
    /// 1. `value_pool_id` is not one of this state's value pools
    /// 2. `value_id` or `replacement_id` is not one of that value pool's values
    pub fn repoint_value_pool_value(
        &mut self,
        value_pool_id: U32Id<BVoxValuePool>,
        value_id: U32Id<BVoxValuePoolValue>,
        replacement_id: U32Id<BVoxValuePoolValue>,
    ) -> Result<()> {
        let Some(value_pool) = self.value_pool(value_pool_id) else {
            return Err(Error::UnknownValuePool { value_pool_id });
        };

        for checked_value_id in [value_id, replacement_id] {
            if !value_pool.contains_value(checked_value_id) {
                return Err(Error::UnknownValuePoolValue {
                    value_id: checked_value_id,
                });
            }
        }

        for (_, palette) in self.state.palettes.iter_mut() {
            palette.repoint_value_pool_value(value_pool_id, value_id, replacement_id);
        }

        Ok(())
    }

    /// Moves value pool `id` to position `index` in the listing, shifting the
    /// value pools between its old and new positions one slot. Errors, changing
    /// nothing, if `id` is not one of this state's value pools or `index` is at
    /// or past [`value_pool_count`](Self::value_pool_count).
    pub fn move_value_pool(&mut self, id: U32Id<BVoxValuePool>, index: usize) -> Result<()> {
        if self.value_pool(id).is_none() {
            return Err(Error::UnknownValuePool { value_pool_id: id });
        }

        check_move_index(index, self.state.value_pools.len())?;

        self.state.value_pools.move_to(id, index);

        Ok(())
    }

    /// Releases value-pool entries no material references, keeping the
    /// survivors' listing order and their ids. The value-pool-value counterpart
    /// to the entity `release_*` methods. [`gc`](Self::gc) renumbers.
    ///
    /// 1. references union across palettes, so a shared entry survives while
    ///    any one material uses it
    /// 2. a value pool nothing references is emptied
    pub fn prune_value_pools(&mut self) {
        // The value ids each value pool still has a material referencing.
        let mut referenced_ids: HashMap<U32Id<BVoxValuePool>, HashSet<U32Id<BVoxValuePoolValue>>> =
            self.state
                .value_pools
                .ids()
                .iter()
                .map(|value_pool_id| (value_pool_id, HashSet::new()))
                .collect();

        for (_, palette) in self.state.palettes.iter() {
            for (property_id, property) in palette.iter_properties() {
                let used_ids = referenced_ids
                    .get_mut(&property.value_pool_id)
                    .expect("a property names a live value pool in a valid state");

                for material_id in palette.iter_materials() {
                    let value_id = palette
                        .value_id(material_id, property_id)
                        .expect("a retained material has a value id for every property");
                    used_ids.insert(value_id);
                }
            }
        }

        // Release each value pool's unreferenced entries.
        for (value_pool_id, value_pool) in self.state.value_pools.iter_mut() {
            let keep_ids = &referenced_ids[&value_pool_id];

            let doomed_ids: Vec<_> = value_pool
                .iter_value_ids()
                .filter(|value_id| !keep_ids.contains(value_id))
                .collect();

            // Back to front: a release shifts the values listed after it, so
            // dropping the last one first leaves nothing to shift and keeps the
            // prune linear where front-to-back release is quadratic.
            for value_id in doomed_ids.into_iter().rev() {
                value_pool
                    .release_value_stable(value_id)
                    .expect("a listed value id is one of the value pool's values");
            }
        }
    }

    /// Reorders `value_pool_id`'s values to `new_order_ids`, which lists the
    /// value pool's value ids in their new listing order. Value ids are stable,
    /// so what every material resolves to is unchanged. Errors, changing
    /// nothing, if `value_pool_id` is not one of this state's or
    /// `new_order_ids` does not list each of the value pool's value ids exactly
    /// once.
    pub fn reorder_value_pool(
        &mut self,
        value_pool_id: U32Id<BVoxValuePool>,
        new_order_ids: &[U32Id<BVoxValuePoolValue>],
    ) -> Result<()> {
        self.value_pool_mut(value_pool_id)?
            .set_value_order(new_order_ids)
            .ok_or(Error::ValuePoolValueOrder)
    }

    /// Makes the voxel at `voxel_id` in object `object_id` live with one
    /// `sample_ids` material per layer, in layer order. Errors, changing
    /// nothing, if:
    ///
    /// 1. `object_id` is not one of this state's
    /// 2. `voxel_id` is outside its grid
    /// 3. `sample_ids` has the wrong length
    /// 4. a sample is not one of its layer's palette's materials
    pub fn retain_voxel(
        &mut self,
        object_id: U32Id<BVoxObject>,
        voxel_id: U32Id<BVoxVoxel>,
        sample_ids: &[U32Id<BVoxMaterial>],
    ) -> Result<()> {
        let Some(object) = self.state.objects.get_mut(object_id) else {
            return Err(Error::UnknownObject { object_id });
        };

        if object.voxel_position(voxel_id).is_none() {
            return Err(Error::UnknownVoxel { voxel_id });
        }

        if sample_ids.len() != object.layer_count() {
            return Err(Error::SampleArity {
                samples: sample_ids.len(),
                layers: object.layer_count(),
            });
        }

        for ((layer_id, palette_id), &material_id) in object.iter_layers().zip(sample_ids) {
            let palette = self
                .state
                .palettes
                .get(palette_id)
                .expect("a layer references a live palette");

            if !palette.contains_material(material_id) {
                return Err(Error::LayerSampleMaterial {
                    layer_id,
                    voxel_id,
                    material_id,
                });
            }
        }

        object.retain_voxel(voxel_id, sample_ids)?;

        self.ext
            .voxel_did_retain(&self.state, object_id, voxel_id)?;

        Ok(())
    }

    /// Makes the voxel at `voxel_id` in object `object_id` empty, leaving its
    /// samples in place but ignored. Errors, changing nothing, if `object_id`
    /// is not one of this state's or `voxel_id` is outside its grid.
    pub fn release_voxel(
        &mut self,
        object_id: U32Id<BVoxObject>,
        voxel_id: U32Id<BVoxVoxel>,
    ) -> Result<()> {
        let Some(object) = self.object(object_id) else {
            return Err(Error::UnknownObject { object_id });
        };

        if object.voxel_position(voxel_id).is_none() {
            return Err(Error::UnknownVoxel { voxel_id });
        }

        self.ext
            .voxel_will_release(&self.state, object_id, voxel_id)?;

        let object = self
            .state
            .objects
            .get_mut(object_id)
            .expect("a checked object id is retained");

        object.release_voxel(voxel_id)
    }
}

impl VoxMain<()> {
    /// Puts `ext` on a bare state, moving the scene over unchanged. This is
    /// the one way to change a state's ext type, paired with [`take_ext`]
    /// for a state that carries one.
    ///
    /// [`take_ext`]: VoxMain::take_ext
    pub fn put_ext<U>(self, ext: U) -> VoxMain<U> {
        VoxMain {
            state: self.state,
            ext,
        }
    }
}

/// The clips of `state`, in listing order, that `drives` picks.
fn clip_ids_where(state: &VoxState, drives: impl Fn(&VoxClip) -> bool) -> Vec<U32Id<BVoxClip>> {
    state
        .iter_clips()
        .filter(|(_, clip)| drives(clip))
        .map(|(clip_id, _)| clip_id)
        .collect()
}

#[cfg(test)]
mod tests {
    use crate::{
        BVoxClip, BVoxHierarchyNode, BVoxLayer, BVoxMaterial, BVoxObject, BVoxPalette,
        BVoxProperty, BVoxValuePool, BVoxValuePoolValue, BVoxVoxel, Error, Result, VoxClip,
        VoxFlipbookFrame, VoxFlipbookTrack, VoxHierarchyNode, VoxHierarchyNodeKind,
        VoxInterpolation, VoxMain, VoxNodeField, VoxObject, VoxPalette, VoxPaletteTrack,
        VoxPaletteTrackValues, VoxPropertyValue, VoxRigidTrack, VoxRigidTrackValues, VoxTrackIndex,
        VoxTransformField, VoxValuePool,
    };
    use branded_id::{IdRange, U32Id};
    use std::{
        collections::{HashMap, HashSet},
        f64::consts::FRAC_PI_2,
    };
    use ty_math::{TyQuaternionF64, TyTransformF64, TyVector3F64, TyVector3I32, TyVector3U32};

    fn node_id(index: u32) -> U32Id<BVoxHierarchyNode> {
        U32Id::from_u32(index)
    }

    fn material_id(index: u32) -> U32Id<BVoxMaterial> {
        U32Id::from_u32(index)
    }

    fn object_id(index: u32) -> U32Id<BVoxObject> {
        U32Id::from_u32(index)
    }

    fn value_id(index: u32) -> U32Id<BVoxValuePoolValue> {
        U32Id::from_u32(index)
    }

    fn value_pool_id(index: u32) -> U32Id<BVoxValuePool> {
        U32Id::from_u32(index)
    }

    fn palette_id(index: u32) -> U32Id<BVoxPalette> {
        U32Id::from_u32(index)
    }

    fn voxel_id(index: u32) -> U32Id<BVoxVoxel> {
        U32Id::from_u32(index)
    }

    fn property_id(index: u32) -> U32Id<BVoxProperty> {
        U32Id::from_u32(index)
    }

    /// A node referencing the given child nodes (and no objects).
    fn node_with_children(child_node_ids: Vec<U32Id<BVoxHierarchyNode>>) -> VoxHierarchyNode {
        VoxHierarchyNode {
            kind: VoxHierarchyNodeKind::Node {
                child_node_ids,
                child_object_ids: Vec::new(),
            },
            ..VoxHierarchyNode::default()
        }
    }

    /// A node placing the given child objects (and no child nodes).
    fn node_with_objects(child_object_ids: Vec<U32Id<BVoxObject>>) -> VoxHierarchyNode {
        VoxHierarchyNode {
            kind: VoxHierarchyNodeKind::Node {
                child_node_ids: Vec::new(),
                child_object_ids,
            },
            ..VoxHierarchyNode::default()
        }
    }

    fn flipbook(rest_frame: usize, frame_ids: Vec<U32Id<BVoxObject>>) -> VoxHierarchyNode {
        VoxHierarchyNode {
            kind: VoxHierarchyNodeKind::Flipbook {
                rest_frame,
                frame_ids,
            },
            ..VoxHierarchyNode::default()
        }
    }

    /// A 1x1x1 object with its single voxel live, so its grid is exactly tight.
    fn unit_object(name: &str) -> VoxObject {
        let mut object = VoxObject::new(name.to_owned(), TyVector3U32::new(1, 1, 1)).unwrap();
        let voxel_id = object.voxel_id(TyVector3U32::new(0, 0, 0)).unwrap();
        object.retain_voxel(voxel_id, &[]).unwrap();
        object
    }

    /// Retains an `int` value pool holding `values` and returns its id.
    fn int_value_pool_id(main: &mut VoxMain, values: Vec<i64>) -> U32Id<BVoxValuePool> {
        main.retain_value_pool(VoxValuePool::int(values).unwrap())
    }

    /// A palette holding one empty material and no properties, the smallest
    /// shape [`VoxMain::retain_palette`] accepts.
    fn bare_palette() -> VoxPalette {
        let mut palette = VoxPalette::default();
        palette.retain_material(vec![]).unwrap();
        palette
    }

    /// A palette with one property "v" on `value_pool_id` and two materials,
    /// drawing value ids 0 and 1.
    fn two_material_palette(value_pool_id: U32Id<BVoxValuePool>) -> VoxPalette {
        let mut palette = VoxPalette::default();
        palette
            .retain_property("v".to_owned(), value_pool_id)
            .unwrap();

        palette.retain_material(vec![value_id(0)]).unwrap();
        palette.retain_material(vec![value_id(1)]).unwrap();
        palette
    }

    /// A palette with one property "v" on `value_pool_id` and one material
    /// drawing value id `index`.
    fn one_material_palette(
        value_pool_id: U32Id<BVoxValuePool>,
        index: u32,
    ) -> (VoxPalette, U32Id<BVoxMaterial>) {
        let mut palette = VoxPalette::default();
        palette
            .retain_property("v".to_owned(), value_pool_id)
            .unwrap();

        let material_id = palette.retain_material(vec![value_id(index)]).unwrap();

        (palette, material_id)
    }

    #[test]
    fn prune_value_pools_releases_unreferenced_entries_keeping_ids() {
        let mut main: VoxMain = VoxMain::default();
        // Four colors; the palette references only the middle two.
        let colors_id = main.retain_value_pool(
            VoxValuePool::vec_4_float(vec![
                [1.0, 0.0, 0.0, 1.0], // 0 red, unused
                [0.0, 1.0, 0.0, 1.0], // 1 green, used
                [0.0, 0.0, 1.0, 1.0], // 2 blue, unused
                [1.0, 1.0, 1.0, 1.0], // 3 white, used
            ])
            .unwrap(),
        );

        let mut palette = VoxPalette::default();
        let property_id = palette
            .retain_property("baseColor".to_owned(), colors_id)
            .unwrap();

        let green_id = palette.retain_material(vec![value_id(1)]).unwrap();
        let white_id = palette.retain_material(vec![value_id(3)]).unwrap();
        let palette_id = main.retain_palette(palette).unwrap();
        main.validate().unwrap();

        main.prune_value_pools();

        // The value pool keeps green then white in listing order, and the
        // material cells keep their ids. gc owns the renumbering.
        assert_eq!(
            main.value_pool(colors_id),
            Some(
                &VoxValuePool::vec_4_float(vec![[0.0, 1.0, 0.0, 1.0], [1.0, 1.0, 1.0, 1.0]])
                    .unwrap()
            )
        );

        let palette = main.palette(palette_id).unwrap();
        assert_eq!(palette.value_id(green_id, property_id), Some(value_id(1)));
        assert_eq!(palette.value_id(white_id, property_id), Some(value_id(3)));
        main.validate().unwrap();

        // gc renumbers the survivors to listing order: green to 0, white to 1.
        main.gc().unwrap();
        let palette = main.palette(palette_id).unwrap();
        assert_eq!(palette.value_id(green_id, property_id), Some(value_id(0)));
        assert_eq!(palette.value_id(white_id, property_id), Some(value_id(1)));
        main.validate().unwrap();
    }

    #[test]
    fn prune_value_pools_keeps_entries_any_palette_still_uses() {
        let mut main = VoxMain::default();
        let ints_id = int_value_pool_id(&mut main, vec![10, 20, 30]);

        // Palette a draws id 0, palette b draws id 2, and id 1 is unused.
        let mut a = VoxPalette::default();
        let a_property_id = a.retain_property("v".to_owned(), ints_id).unwrap();

        let a_material_id = a.retain_material(vec![value_id(0)]).unwrap();
        let a_id = main.retain_palette(a).unwrap();

        let mut b = VoxPalette::default();
        let b_property_id = b.retain_property("v".to_owned(), ints_id).unwrap();

        let b_material_id = b.retain_material(vec![value_id(2)]).unwrap();
        let b_id = main.retain_palette(b).unwrap();
        main.validate().unwrap();

        main.prune_value_pools();

        // 10 and 30 survive (ids 0 and 2 used). 20 (id 1) is dropped, and the
        // survivors keep their ids until gc.
        assert_eq!(
            main.value_pool(ints_id),
            Some(&VoxValuePool::int(vec![10, 30]).unwrap())
        );

        assert_eq!(
            main.palette(a_id)
                .unwrap()
                .value_id(a_material_id, a_property_id),
            Some(value_id(0))
        );

        assert_eq!(
            main.palette(b_id)
                .unwrap()
                .value_id(b_material_id, b_property_id),
            Some(value_id(2))
        );

        main.validate().unwrap();
    }

    #[test]
    fn reorder_value_pool_permutes_the_listing_leaving_resolutions() {
        let mut main: VoxMain = VoxMain::default();
        // Three colors. Two palettes bind the value pool, each with materials
        // drawing scattered ids.
        let colors_id = main.retain_value_pool(
            VoxValuePool::vec_4_float(vec![
                [1.0, 0.0, 0.0, 1.0], // 0 red
                [0.0, 1.0, 0.0, 1.0], // 1 green
                [0.0, 0.0, 1.0, 1.0], // 2 blue
            ])
            .unwrap(),
        );

        let mut a = VoxPalette::default();
        let a_property_id = a
            .retain_property("baseColor".to_owned(), colors_id)
            .unwrap();

        let a_blue_id = a.retain_material(vec![value_id(2)]).unwrap();
        let a_red_id = a.retain_material(vec![value_id(0)]).unwrap();
        let a_id = main.retain_palette(a).unwrap();

        let mut b = VoxPalette::default();
        let b_property_id = b
            .retain_property("baseColor".to_owned(), colors_id)
            .unwrap();

        let b_green_id = b.retain_material(vec![value_id(1)]).unwrap();
        let b_id = main.retain_palette(b).unwrap();
        main.validate().unwrap();

        // List blue first, then red, then green.
        assert_eq!(
            main.reorder_value_pool(colors_id, &[value_id(2), value_id(0), value_id(1)]),
            Ok(())
        );

        // The value pool follows the new order.
        assert_eq!(
            main.value_pool(colors_id),
            Some(
                &VoxValuePool::vec_4_float(vec![
                    [0.0, 0.0, 1.0, 1.0],
                    [1.0, 0.0, 0.0, 1.0],
                    [0.0, 1.0, 0.0, 1.0]
                ])
                .unwrap()
            )
        );

        // No cell is rewritten: value ids are stable, so every material keeps
        // its id and resolves to its original color.
        let a = main.palette(a_id).unwrap();
        assert_eq!(a.value_id(a_blue_id, a_property_id), Some(value_id(2)));
        assert_eq!(a.value_id(a_red_id, a_property_id), Some(value_id(0)));

        let value_pool = main.value_pool(colors_id).unwrap();
        assert_eq!(
            value_pool.vec_4_float_values().unwrap().get(value_id(2)),
            Some(&[0.0, 0.0, 1.0, 1.0])
        );

        assert_eq!(
            main.palette(b_id)
                .unwrap()
                .value_id(b_green_id, b_property_id),
            Some(value_id(1))
        );

        main.validate().unwrap();
    }

    #[test]
    fn reorder_value_pool_rejects_a_non_permutation_without_changing_state() {
        let mut main = VoxMain::default();
        let ints_id = int_value_pool_id(&mut main, vec![10, 20, 30]);

        // A repeated id, a wrong length, an id not the value pool's, and an
        // unknown value pool all reject.
        assert_eq!(
            main.reorder_value_pool(ints_id, &[value_id(0), value_id(0), value_id(1)]),
            Err(Error::ValuePoolValueOrder)
        );

        assert_eq!(
            main.reorder_value_pool(ints_id, &[value_id(0), value_id(1)]),
            Err(Error::ValuePoolValueOrder)
        );

        assert_eq!(
            main.reorder_value_pool(ints_id, &[value_id(0), value_id(1), value_id(3)]),
            Err(Error::ValuePoolValueOrder)
        );

        assert_eq!(
            main.reorder_value_pool(
                U32Id::<BVoxValuePool>::from_u32(9),
                &[value_id(0), value_id(1), value_id(2)]
            ),
            Err(Error::UnknownValuePool {
                value_pool_id: value_pool_id(9)
            })
        );

        assert_eq!(
            main.value_pool(ints_id),
            Some(&VoxValuePool::int(vec![10, 20, 30]).unwrap())
        );
    }

    #[test]
    fn prune_value_pools_empties_an_unreferenced_value_pool() {
        let mut main = VoxMain::default();
        let ints_id = int_value_pool_id(&mut main, vec![10, 20]);

        main.prune_value_pools();

        assert_eq!(main.value_pool(ints_id).map(VoxValuePool::len), Some(0));
        main.validate().unwrap();
    }

    #[test]
    fn validate_accepts_a_shared_child_dag() {
        let mut main: VoxMain = VoxMain::default();
        let leaf_id = main
            .retain_hierarchy_node(VoxHierarchyNode::default())
            .unwrap();

        // Sharing a child across parents is legal in a DAG; each parent lists
        // it once.
        let a_id = main
            .retain_hierarchy_node(node_with_children(vec![leaf_id]))
            .unwrap();

        let b_id = main
            .retain_hierarchy_node(node_with_children(vec![leaf_id]))
            .unwrap();

        main.set_root_hierarchy_node_ids(vec![a_id, b_id]).unwrap();

        assert_eq!(main.validate(), Ok(()));
    }

    #[test]
    fn retain_hierarchy_node_rejects_a_duplicate_child_node() {
        let mut main: VoxMain = VoxMain::default();
        let leaf_id = main
            .retain_hierarchy_node(VoxHierarchyNode::default())
            .unwrap();

        assert_eq!(
            main.retain_hierarchy_node(node_with_children(vec![leaf_id, leaf_id])),
            Err(Error::InsertedDuplicateChildNode {
                index: 0,
                child_id: leaf_id,
            })
        );

        assert_eq!(main.hierarchy_node_count(), 1);
    }

    #[test]
    fn retain_hierarchy_node_rejects_a_duplicate_child_object() {
        let mut main: VoxMain = VoxMain::default();
        let object_id = main.retain_object(unit_object("o")).unwrap();
        assert_eq!(
            main.retain_hierarchy_node(node_with_objects(vec![object_id, object_id])),
            Err(Error::InsertedDuplicateChildObject {
                index: 0,
                object_id,
            })
        );

        assert_eq!(main.hierarchy_node_count(), 0);
    }

    #[test]
    fn retain_hierarchy_node_takes_a_flipbook() {
        let mut main: VoxMain = VoxMain::default();
        let a_id = main.retain_object(unit_object("a")).unwrap();
        let b_id = main.retain_object(unit_object("b")).unwrap();

        let flipbook_id = main
            .retain_hierarchy_node(flipbook(1, vec![a_id, b_id]))
            .unwrap();
        let parent_id = main
            .retain_hierarchy_node(node_with_children(vec![flipbook_id]))
            .unwrap();
        main.set_root_hierarchy_node_ids(vec![parent_id]).unwrap();

        assert_eq!(main.validate(), Ok(()));
        let node = main.hierarchy_node(flipbook_id).unwrap();
        assert!(node.child_node_ids().is_empty());
        assert_eq!(node.child_object_ids(), None);
        assert_eq!(node.placed_object_ids(), &[a_id, b_id]);
    }

    #[test]
    fn retain_hierarchy_node_rejects_a_flipbook_resting_past_its_frames() {
        let mut main: VoxMain = VoxMain::default();
        let a_id = main.retain_object(unit_object("a")).unwrap();

        assert_eq!(
            main.retain_hierarchy_node(flipbook(1, vec![a_id])),
            Err(Error::InsertedFlipbookRestFrame {
                index: 0,
                rest_frame: 1,
                frame_count: 1,
            })
        );
        assert_eq!(
            main.retain_hierarchy_node(flipbook(0, Vec::new())),
            Err(Error::InsertedFlipbookRestFrame {
                index: 0,
                rest_frame: 0,
                frame_count: 0,
            })
        );

        assert_eq!(main.hierarchy_node_count(), 0);
    }

    #[test]
    fn retain_hierarchy_node_rejects_a_dangling_or_repeated_frame() {
        let mut main: VoxMain = VoxMain::default();
        let a_id = main.retain_object(unit_object("a")).unwrap();
        let missing_id = object_id(9);

        assert_eq!(
            main.retain_hierarchy_node(flipbook(0, vec![a_id, missing_id])),
            Err(Error::UnknownObject {
                object_id: missing_id
            })
        );
        assert_eq!(
            main.retain_hierarchy_node(flipbook(0, vec![a_id, a_id])),
            Err(Error::InsertedDuplicateChildObject {
                index: 0,
                object_id: a_id,
            })
        );

        assert_eq!(main.hierarchy_node_count(), 0);
    }

    #[test]
    fn set_hierarchy_node_children_rejects_a_flipbook() {
        let mut main: VoxMain = VoxMain::default();
        let a_id = main.retain_object(unit_object("a")).unwrap();
        let flipbook_id = main.retain_hierarchy_node(flipbook(0, vec![a_id])).unwrap();

        assert_eq!(
            main.set_hierarchy_node_children(flipbook_id, Vec::new(), vec![a_id]),
            Err(Error::FlipbookNode {
                node_id: flipbook_id
            })
        );

        assert_eq!(
            main.hierarchy_node(flipbook_id)
                .unwrap()
                .placed_object_ids(),
            &[a_id]
        );
    }

    #[test]
    fn release_object_rejects_a_frame() {
        let mut main: VoxMain = VoxMain::default();
        let a_id = main.retain_object(unit_object("a")).unwrap();
        let flipbook_id = main.retain_hierarchy_node(flipbook(0, vec![a_id])).unwrap();

        assert_eq!(
            main.release_object(a_id),
            Err(Error::ObjectInUse {
                object_id: a_id,
                node_ids: vec![flipbook_id],
            })
        );

        main.release_hierarchy_node(flipbook_id).unwrap();
        assert_eq!(main.release_object(a_id), Ok(()));
    }

    #[test]
    fn gc_renumbers_a_flipbook_s_frames() {
        let mut main: VoxMain = VoxMain::default();
        let doomed_id = main.retain_object(unit_object("doomed")).unwrap();
        let a_id = main.retain_object(unit_object("a")).unwrap();
        let b_id = main.retain_object(unit_object("b")).unwrap();
        let flipbook_id = main
            .retain_hierarchy_node(flipbook(1, vec![b_id, a_id]))
            .unwrap();
        main.release_object(doomed_id).unwrap();

        main.gc().unwrap();

        assert_eq!(main.validate(), Ok(()));
        assert_eq!(
            main.hierarchy_node(flipbook_id).unwrap().kind,
            VoxHierarchyNodeKind::Flipbook {
                rest_frame: 1,
                frame_ids: vec![object_id(1), object_id(0)],
            }
        );
    }

    #[test]
    fn root_setters_reject_a_duplicate_root() {
        let mut main: VoxMain = VoxMain::default();
        let node_id = main
            .retain_hierarchy_node(VoxHierarchyNode::default())
            .unwrap();

        assert_eq!(
            main.set_root_hierarchy_node_ids(vec![node_id, node_id]),
            Err(Error::DuplicateRoot { root_id: node_id })
        );

        assert_eq!(main.root_hierarchy_node_ids(), []);

        main.push_root_hierarchy_node_id(node_id).unwrap();

        assert_eq!(
            main.push_root_hierarchy_node_id(node_id),
            Err(Error::DuplicateRoot { root_id: node_id })
        );

        assert_eq!(main.root_hierarchy_node_ids(), [node_id]);
    }

    #[test]
    fn validate_accepts_a_palette_with_no_properties() {
        let mut main: VoxMain = VoxMain::default();

        // A palette with no properties still carries materials; each row is
        // empty and every property resolves to its default. Voxels sample them
        // like any other material.
        let mut palette = VoxPalette::default();
        palette.retain_material(vec![]).unwrap();
        let second_id = palette.retain_material(vec![]).unwrap();
        let live_palette_id = main.retain_palette(palette).unwrap();

        let mut object = unit_object("o");
        object.retain_layer_filled(live_palette_id, second_id);
        main.retain_object(object).unwrap();
        assert_eq!(main.validate(), Ok(()));
    }

    #[test]
    fn retain_palette_accepts_an_empty_palette() {
        let mut main: VoxMain = VoxMain::default();

        // A palette with no materials samples nothing, so no layer can use it,
        // but it is a valid entity.
        let palette_id = main.retain_palette(VoxPalette::default()).unwrap();
        assert_eq!(
            main.palette(palette_id).map(VoxPalette::material_count),
            Some(0)
        );

        main.validate().unwrap();
    }

    #[test]
    fn retain_object_rejects_a_dangling_layer_palette() {
        let mut main: VoxMain = VoxMain::default();
        let mut object = unit_object("o");

        // Reference palette id 0, but the main has no palettes.
        let layer_id = object.retain_layer_filled(palette_id(0), material_id(0));

        assert_eq!(
            main.retain_object(object),
            Err(Error::LayerPaletteRef {
                layer_id,
                palette_id: palette_id(0),
            })
        );

        assert_eq!(main.object_count(), 0);
    }

    #[test]
    fn retain_object_rejects_a_bad_sample_material() {
        let mut main = VoxMain::default();
        let ints_id = int_value_pool_id(&mut main, vec![7]);
        let (palette, _) = one_material_palette(ints_id, 0);

        let live_palette_id = main.retain_palette(palette).unwrap();

        // The layer back-fills the live voxel with material 9, beyond the
        // palette's one material.
        let mut object = unit_object("o");
        let layer_id = object.retain_layer_filled(live_palette_id, material_id(9));

        assert_eq!(
            main.retain_object(object),
            Err(Error::LayerSampleMaterial {
                layer_id,
                voxel_id: voxel_id(0),
                material_id: material_id(9),
            })
        );

        assert_eq!(main.object_count(), 0);
    }

    #[test]
    fn retain_hierarchy_node_rejects_a_dangling_child() {
        let mut main: VoxMain = VoxMain::default();
        assert_eq!(
            main.retain_hierarchy_node(node_with_children(vec![node_id(9)])),
            Err(Error::UnknownHierarchyNode {
                node_id: node_id(9)
            })
        );

        assert_eq!(main.hierarchy_node_count(), 0);
    }

    #[test]
    fn root_setters_reject_a_dangling_root() {
        let mut main: VoxMain = VoxMain::default();
        main.retain_hierarchy_node(VoxHierarchyNode::default())
            .unwrap();

        assert_eq!(
            main.set_root_hierarchy_node_ids(vec![node_id(7)]),
            Err(Error::Root {
                root_id: node_id(7)
            })
        );

        assert_eq!(
            main.push_root_hierarchy_node_id(node_id(7)),
            Err(Error::Root {
                root_id: node_id(7)
            })
        );

        assert_eq!(main.root_hierarchy_node_ids(), []);
    }

    #[test]
    fn retain_hierarchy_nodes_rejects_a_cycle() {
        let mut main: VoxMain = VoxMain::default();
        // node 0 -> child 1, node 1 -> child 0.
        assert!(matches!(
            main.retain_hierarchy_nodes(vec![
                node_with_children(vec![node_id(1)]),
                node_with_children(vec![node_id(0)]),
            ]),
            Err(Error::InsertedCycle { .. })
        ));

        assert_eq!(main.hierarchy_node_count(), 0);
    }

    #[test]
    fn retain_hierarchy_nodes_accepts_forward_references() {
        let mut main: VoxMain = VoxMain::default();
        // node 0 lists node 1 before node 1 exists; the batch resolves it.
        let ids = main
            .retain_hierarchy_nodes(vec![
                node_with_children(vec![node_id(1)]),
                VoxHierarchyNode::default(),
            ])
            .unwrap();

        assert_eq!(ids, [node_id(0), node_id(1)]);
        main.set_root_hierarchy_node_ids(vec![ids[0]]).unwrap();
        assert_eq!(main.validate(), Ok(()));
    }

    #[test]
    fn node_setters_replace_fields_and_keep_references() {
        let mut main: VoxMain = VoxMain::default();
        let a_id = main.retain_object(unit_object("a")).unwrap();
        let b_id = main.retain_object(unit_object("b")).unwrap();
        let child_id = main
            .retain_hierarchy_node(node_with_objects(vec![a_id, b_id]))
            .unwrap();
        let parent_id = main
            .retain_hierarchy_node(node_with_children(vec![child_id]))
            .unwrap();
        main.set_root_hierarchy_node_ids(vec![parent_id]).unwrap();

        let transform = TyTransformF64::from_translation(TyVector3F64::new(1.0, -2.0, 3.0));

        main.set_hierarchy_node_name(child_id, "renamed".to_owned())
            .unwrap();

        main.set_hierarchy_node_transform(child_id, transform)
            .unwrap();

        main.set_hierarchy_node_children(child_id, Vec::new(), vec![b_id])
            .unwrap();

        let child = main.hierarchy_node(child_id).unwrap();
        assert_eq!(child.name, "renamed");
        assert_eq!(child.transform, transform);
        assert_eq!(child.child_object_ids().unwrap(), [b_id]);
        let listing: Vec<_> = main.iter_hierarchy_nodes().map(|(id, _)| id).collect();
        assert_eq!(listing, [child_id, parent_id]);
        assert_eq!(
            main.hierarchy_node(parent_id).unwrap().child_node_ids(),
            [child_id]
        );
        assert_eq!(main.root_hierarchy_node_ids(), [parent_id]);
        assert_eq!(main.validate(), Ok(()));

        // The object the node stopped placing can now be released.
        main.release_object(a_id).unwrap();
    }

    #[test]
    fn node_setters_reject_an_unknown_node() {
        let mut main: VoxMain = VoxMain::default();

        assert!(matches!(
            main.set_hierarchy_node_name(node_id(0), String::new()),
            Err(Error::UnknownHierarchyNode { .. })
        ));
        assert!(matches!(
            main.set_hierarchy_node_transform(node_id(0), TyTransformF64::default()),
            Err(Error::UnknownHierarchyNode { .. })
        ));
        assert!(matches!(
            main.set_hierarchy_node_children(node_id(0), Vec::new(), Vec::new()),
            Err(Error::UnknownHierarchyNode { .. })
        ));
    }

    #[test]
    fn set_hierarchy_node_transform_rejects_a_malformed_transform() {
        let mut main: VoxMain = VoxMain::default();
        let id = main
            .retain_hierarchy_node(VoxHierarchyNode::default())
            .unwrap();

        let zero_scale = TyTransformF64 {
            scale: TyVector3F64::new(1.0, 0.0, 1.0),
            ..Default::default()
        };

        assert_eq!(
            main.set_hierarchy_node_transform(id, zero_scale),
            Err(Error::ZeroScale { node_id: id })
        );
        assert_eq!(
            main.hierarchy_node(id).unwrap().transform,
            TyTransformF64::default()
        );
    }

    #[test]
    fn set_hierarchy_node_children_rejects_a_cycle() {
        let mut main: VoxMain = VoxMain::default();
        // A chain 0 -> 1 -> 2.
        let ids = main
            .retain_hierarchy_nodes(vec![
                node_with_children(vec![node_id(1)]),
                node_with_children(vec![node_id(2)]),
                VoxHierarchyNode::default(),
            ])
            .unwrap();

        // Pointing the leaf back at the head closes a cycle, as does a node
        // listing itself.
        assert_eq!(
            main.set_hierarchy_node_children(ids[2], vec![ids[0]], Vec::new()),
            Err(Error::Cycle { node_id: ids[2] })
        );
        assert_eq!(
            main.set_hierarchy_node_children(ids[1], vec![ids[1]], Vec::new()),
            Err(Error::Cycle { node_id: ids[1] })
        );

        // Nothing changed. Reaching the leaf both directly and through node 1
        // is sharing, not a cycle.
        assert!(
            main.hierarchy_node(ids[2])
                .unwrap()
                .child_node_ids()
                .is_empty()
        );
        main.set_hierarchy_node_children(ids[0], vec![ids[1], ids[2]], Vec::new())
            .unwrap();
        assert_eq!(main.validate(), Ok(()));
    }

    #[test]
    fn set_hierarchy_node_children_rejects_a_dangling_or_repeated_child() {
        let mut main: VoxMain = VoxMain::default();
        let a_id = main.retain_object(unit_object("a")).unwrap();
        let id = main
            .retain_hierarchy_node(node_with_objects(vec![a_id]))
            .unwrap();

        assert_eq!(
            main.set_hierarchy_node_children(id, vec![node_id(9)], Vec::new()),
            Err(Error::ChildNode {
                node_id: id,
                child_id: node_id(9)
            })
        );
        assert_eq!(
            main.set_hierarchy_node_children(id, Vec::new(), vec![a_id, a_id]),
            Err(Error::DuplicateChildObject {
                node_id: id,
                object_id: a_id
            })
        );

        assert_eq!(
            main.hierarchy_node(id).unwrap().child_object_ids().unwrap(),
            [a_id]
        );
    }

    #[test]
    fn object_setters_set_name_origin_and_voxels() {
        let mut main: VoxMain = VoxMain::default();
        let value_pool_id = int_value_pool_id(&mut main, vec![0, 1]);
        let palette_id = main
            .retain_palette(two_material_palette(value_pool_id))
            .unwrap();
        let mut object = VoxObject::new("a".to_owned(), TyVector3U32::new(2, 1, 1)).unwrap();
        object.retain_layer(palette_id).unwrap();
        object.retain_voxel(voxel_id(1), &[material_id(1)]).unwrap();
        let object_id = main.retain_object(object).unwrap();

        main.set_object_name(object_id, "b".to_owned()).unwrap();

        main.set_object_origin(object_id, TyVector3I32::new(-1, 2, 3))
            .unwrap();

        // Widen to 3 x 1 x 1 and slide the voxel from x = 1 to x = 2.
        main.remap_object_voxels(object_id, TyVector3U32::new(3, 1, 1), |p| {
            p.as_ivec3() + TyVector3I32::X
        })
        .unwrap();

        let object = main.object(object_id).unwrap();
        assert_eq!(object.name(), "b");
        assert_eq!(object.origin(), TyVector3I32::new(-1, 2, 3));
        assert_eq!(object.bounds(), TyVector3U32::new(3, 1, 1));
        let live: Vec<_> = object
            .iter_live_samples(U32Id::from_u32(0))
            .unwrap()
            .collect();
        assert_eq!(live, [(voxel_id(2), material_id(1))]);
        assert_eq!(main.validate(), Ok(()));
    }

    #[test]
    fn retain_hierarchy_node_rejects_a_malformed_transform() {
        let mut main: VoxMain = VoxMain::default();
        let with = |edit: fn(&mut TyTransformF64)| {
            let mut node = VoxHierarchyNode::default();
            edit(&mut node.transform);
            node
        };

        // NaN slips past the zero-scale check (NaN == 0.0 is false), so the
        // finiteness check must catch it first. A rotation of length squared
        // 4 is well outside the unit tolerance.
        let cases = [
            (
                with(|t| t.scale = TyVector3F64::new(1.0, 0.0, 1.0)),
                Error::InsertedZeroScale { index: 0 },
            ),
            (
                with(|t| t.scale = TyVector3F64::new(1.0, f64::NAN, 1.0)),
                Error::InsertedNonFiniteTransform { index: 0 },
            ),
            (
                with(|t| t.position = TyVector3F64::new(0.0, 0.0, f64::INFINITY)),
                Error::InsertedNonFiniteTransform { index: 0 },
            ),
            (
                with(|t| t.rotation = TyQuaternionF64::from_xyzw(0.0, 0.0, 0.0, 2.0)),
                Error::InsertedNonUnitRotation { index: 0 },
            ),
        ];

        for (node, error) in cases {
            assert_eq!(main.retain_hierarchy_node(node), Err(error));
        }

        assert_eq!(main.hierarchy_node_count(), 0);
    }

    #[test]
    fn release_object_and_palette_then_gc_renumbers_and_resolves() {
        let mut main = VoxMain::default();
        let value_pool_a_id = int_value_pool_id(&mut main, vec![10]);
        let value_pool_b_id = int_value_pool_id(&mut main, vec![20]);
        let (palette, material_a_id) = one_material_palette(value_pool_a_id, 0);

        let palette_a_id = main.retain_palette(palette).unwrap();

        let (palette, material_b_id) = one_material_palette(value_pool_b_id, 0);

        let palette_b_id = main.retain_palette(palette).unwrap();

        let mut a = unit_object("a");
        a.retain_layer_filled(palette_a_id, material_a_id);
        let object_a_id = main.retain_object(a).unwrap();

        let mut b = unit_object("b");
        b.retain_layer_filled(palette_b_id, material_b_id);
        let live_voxel_id = b.voxel_id(TyVector3U32::new(0, 0, 0)).unwrap();
        b.retain_voxel(live_voxel_id, &[material_b_id]).unwrap();
        let object_b_id = main.retain_object(b).unwrap();

        let inner_id = main
            .retain_hierarchy_node(node_with_objects(vec![object_b_id]))
            .unwrap();

        let outer_id = main
            .retain_hierarchy_node(node_with_children(vec![inner_id]))
            .unwrap();

        main.set_root_hierarchy_node_ids(vec![outer_id]).unwrap();
        assert_eq!(main.validate(), Ok(()));

        // Release the unplaced object `a`, then palette A, which the release
        // left unreferenced. Even before gc the main holds no dangling refs,
        // just holes.
        assert_eq!(main.release_object(object_a_id), Ok(()));
        assert_eq!(main.release_palette(palette_a_id), Ok(()));
        assert_eq!(main.validate(), Ok(()));
        assert_eq!(main.object_count(), 1);
        assert_eq!(main.palette_count(), 1);

        let remap = main.gc().unwrap();
        assert_eq!(main.validate(), Ok(()));

        // The survivors renumber to 0 and their cross-references follow.
        let object_id = U32Id::<BVoxObject>::from_u32(0);
        let live_palette_id = U32Id::<BVoxPalette>::from_u32(0);
        let property_id = U32Id::<BVoxProperty>::from_u32(0);
        assert_eq!(main.object(object_id).unwrap().name(), "b");

        // Material 0 resolves through property 0 to value pool B's value 20.
        let (value_pool, resolved_value_id) = main
            .material_value(live_palette_id, material_id(0), property_id)
            .unwrap();

        assert_eq!(
            value_pool.int_values().unwrap().get(resolved_value_id),
            Some(&20)
        );

        assert_eq!(
            main.object(object_id)
                .unwrap()
                .iter_layers()
                .collect::<Vec<_>>(),
            [(U32Id::<BVoxLayer>::from_u32(0), live_palette_id)]
        );

        assert_eq!(
            main.object(object_id)
                .unwrap()
                .voxel_material(live_voxel_id, U32Id::<BVoxLayer>::from_u32(0)),
            Some(material_id(0))
        );

        // The inner node's `b` renumbered to 0; the roots are intact.
        let inner_id = U32Id::<BVoxHierarchyNode>::from_u32(0);
        assert_eq!(
            main.hierarchy_node(inner_id)
                .unwrap()
                .child_object_ids()
                .unwrap(),
            [U32Id::<BVoxObject>::from_u32(0)]
        );

        assert_eq!(
            main.root_hierarchy_node_ids(),
            [U32Id::<BVoxHierarchyNode>::from_u32(1)]
        );

        // The returned remap translates the same renumbering for held ids:
        // released entities map to None, survivors to their compacted ids.
        // Value pools are never released, so both map to themselves.
        assert_eq!(remap.objects.new_id(object_a_id), None);
        assert_eq!(remap.objects.new_id(object_b_id), Some(object_id));
        assert_eq!(remap.palettes.new_id(palette_a_id), None);
        assert_eq!(remap.palettes.new_id(palette_b_id), Some(live_palette_id));
        assert!(remap.materials[palette_a_id.to_usize_id()].is_empty());

        assert_eq!(
            remap.materials[palette_b_id.to_usize_id()].new_id(material_id(0)),
            Some(material_id(0))
        );

        assert_eq!(
            remap.value_pools.new_id(value_pool_a_id),
            Some(value_pool_a_id)
        );

        assert_eq!(
            remap.value_pools.new_id(value_pool_b_id),
            Some(value_pool_b_id)
        );
    }

    #[test]
    fn release_hierarchy_node_requires_detached_parents_and_roots() {
        let mut main: VoxMain = VoxMain::default();
        let leaf_id = main
            .retain_hierarchy_node(VoxHierarchyNode::default())
            .unwrap();

        let mid_id = main
            .retain_hierarchy_node(node_with_children(vec![leaf_id]))
            .unwrap();

        let top_id = main
            .retain_hierarchy_node(node_with_children(vec![mid_id, leaf_id]))
            .unwrap();

        main.set_root_hierarchy_node_ids(vec![top_id, mid_id])
            .unwrap();

        // `mid_id` is still a child of `top_id` and a root.
        assert_eq!(
            main.release_hierarchy_node(mid_id),
            Err(Error::HierarchyNodeInUse {
                node_id: mid_id,
                parent_ids: vec![top_id],
                root: true,
            })
        );

        // Dropping it from the roots still leaves the parent.
        main.set_root_hierarchy_node_ids(vec![top_id]).unwrap();

        assert_eq!(
            main.release_hierarchy_node(mid_id),
            Err(Error::HierarchyNodeInUse {
                node_id: mid_id,
                parent_ids: vec![top_id],
                root: false,
            })
        );

        // Top-down: clear the roots, release `top_id`, then `mid_id`; the
        // shared `leaf_id` survives.
        main.set_root_hierarchy_node_ids(vec![]).unwrap();
        assert_eq!(main.release_hierarchy_node(top_id), Ok(()));
        assert_eq!(main.release_hierarchy_node(mid_id), Ok(()));

        assert_eq!(
            main.release_hierarchy_node(mid_id),
            Err(Error::UnknownHierarchyNode { node_id: mid_id })
        ); // already gone

        assert!(main.hierarchy_node(mid_id).is_none());
        assert!(main.hierarchy_node(leaf_id).is_some());
        assert_eq!(main.validate(), Ok(()));
    }

    #[test]
    fn release_material_requires_unsampled_and_repaint_clears_the_way() {
        let mut main = VoxMain::default();
        let ints_id = int_value_pool_id(&mut main, vec![0, 1]);
        let mut palette = VoxPalette::default();
        palette.retain_property("v".to_owned(), ints_id).unwrap();

        let keep_id = palette.retain_material(vec![value_id(0)]).unwrap();
        let drop_id = palette.retain_material(vec![value_id(1)]).unwrap();
        let live_palette_id = main.retain_palette(palette).unwrap();

        let mut object = unit_object("o");
        let layer_id = object.retain_layer_filled(live_palette_id, keep_id);
        let live_voxel_id = object.voxel_id(TyVector3U32::new(0, 0, 0)).unwrap();
        object.retain_voxel(live_voxel_id, &[drop_id]).unwrap();
        let object_id = main.retain_object(object).unwrap();

        // The voxel still samples `drop_id`, so the release reports the
        // sampling object.
        assert_eq!(
            main.release_material(live_palette_id, drop_id),
            Err(Error::MaterialInUse {
                material_id: drop_id,
                object_ids: vec![object_id],
            })
        );

        // Repainting the voxel onto `keep_id` clears the way.
        assert_eq!(
            main.repaint_materials(live_palette_id, &HashMap::from([(drop_id, keep_id)])),
            Ok(())
        );

        assert_eq!(
            main.object(object_id)
                .unwrap()
                .voxel_material(live_voxel_id, layer_id),
            Some(keep_id)
        );

        assert_eq!(main.release_material(live_palette_id, drop_id), Ok(()));
        assert_eq!(main.validate(), Ok(()));

        assert!(
            !main
                .palette(live_palette_id)
                .unwrap()
                .contains_material(drop_id)
        );

        // Unknown ids are rejected.
        assert_eq!(
            main.release_material(live_palette_id, drop_id),
            Err(Error::UnknownMaterial {
                material_id: drop_id
            })
        ); // drop_id gone

        main.gc().unwrap();
        assert_eq!(main.validate(), Ok(()));
    }

    #[test]
    fn repaint_materials_substitutes_once_and_release_materials_batches() {
        let mut main = VoxMain::default();
        let ints_id = int_value_pool_id(&mut main, vec![0, 1, 2, 3]);
        let mut palette = VoxPalette::default();
        palette.retain_property("v".to_owned(), ints_id).unwrap();

        let material_ids: Vec<_> = IdRange::from_len(4)
            .map(|value_id| palette.retain_material(vec![value_id]).unwrap())
            .collect();

        let live_palette_id = main.retain_palette(palette).unwrap();

        // A four-voxel row, one voxel per material.
        let mut object = VoxObject::new("o".to_owned(), TyVector3U32::new(4, 1, 1)).unwrap();
        let layer_id = object.retain_layer(live_palette_id).unwrap();
        let voxel_ids: Vec<_> = (0..4)
            .map(|x| object.voxel_id(TyVector3U32::new(x, 0, 0)).unwrap())
            .collect();

        for (&live_voxel_id, &material_id) in voxel_ids.iter().zip(&material_ids) {
            object.retain_voxel(live_voxel_id, &[material_id]).unwrap();
        }

        let object_id = main.retain_object(object).unwrap();

        // A chained map substitutes simultaneously, not transitively: material
        // 1's voxel repaints to 0, not through 0 to 3.
        let chained_ids = HashMap::from([
            (material_ids[1], material_ids[0]),
            (material_ids[0], material_ids[3]),
        ]);

        assert_eq!(
            main.repaint_materials(live_palette_id, &chained_ids),
            Ok(())
        );

        assert_eq!(
            main.object(object_id)
                .unwrap()
                .voxel_material(voxel_ids[1], layer_id),
            Some(material_ids[0])
        );

        assert_eq!(
            main.object(object_id)
                .unwrap()
                .voxel_material(voxel_ids[0], layer_id),
            Some(material_ids[3])
        );

        // A batch release refuses while any doomed material is still sampled,
        // reporting the first listed offender.
        let doomed_ids: HashSet<_> = material_ids[0..3].iter().copied().collect();
        assert_eq!(
            main.release_materials(live_palette_id, &doomed_ids),
            Err(Error::MaterialInUse {
                material_id: material_ids[0],
                object_ids: vec![object_id],
            })
        );

        assert_eq!(main.palette(live_palette_id).unwrap().material_count(), 4);

        // Repaint everything onto material 3, then drop 0 through 2 in one
        // batch.
        let merged_ids = HashMap::from([
            (material_ids[0], material_ids[3]),
            (material_ids[1], material_ids[3]),
            (material_ids[2], material_ids[3]),
        ]);

        assert_eq!(main.repaint_materials(live_palette_id, &merged_ids), Ok(()));

        assert_eq!(main.release_materials(live_palette_id, &doomed_ids), Ok(()));

        assert_eq!(main.validate(), Ok(()));
        assert_eq!(main.palette(live_palette_id).unwrap().material_count(), 1);

        for &live_voxel_id in &voxel_ids {
            assert_eq!(
                main.object(object_id)
                    .unwrap()
                    .voxel_material(live_voxel_id, layer_id),
                Some(material_ids[3])
            );
        }

        main.gc().unwrap();
        assert_eq!(main.validate(), Ok(()));
    }

    #[test]
    fn validate_and_gc_handle_a_high_id_sample_after_a_material_hole() {
        let mut main = VoxMain::default();
        let ints_id = int_value_pool_id(&mut main, vec![0, 1, 2]);
        let mut palette = VoxPalette::default();
        palette.retain_property("v".to_owned(), ints_id).unwrap();

        let first_id = palette.retain_material(vec![value_id(0)]).unwrap();
        let _second_id = palette.retain_material(vec![value_id(1)]).unwrap();
        let third_id = palette.retain_material(vec![value_id(2)]).unwrap();
        let live_palette_id = main.retain_palette(palette).unwrap();

        let mut object = unit_object("o");
        let layer_id = object.retain_layer_filled(live_palette_id, first_id);
        let live_voxel_id = object.voxel_id(TyVector3U32::new(0, 0, 0)).unwrap();
        // The voxel samples the highest id.
        object.retain_voxel(live_voxel_id, &[third_id]).unwrap();
        let object_id = main.retain_object(object).unwrap();

        // Release `first_id`, which no live voxel samples. The palette is now
        // holed: the voxel still samples `third_id`, whose id exceeds the live
        // material count. A range check would wrongly reject this; the
        // retention check accepts it.
        assert_eq!(main.release_material(live_palette_id, first_id), Ok(()));
        assert_eq!(main.validate(), Ok(()));

        main.gc().unwrap();
        assert_eq!(main.validate(), Ok(()));

        // gc preserves which material the voxel samples: still the value-2
        // material, just renumbered.
        let sampled_id = main
            .object(object_id)
            .unwrap()
            .voxel_material(live_voxel_id, layer_id)
            .unwrap();

        let property_id = U32Id::<BVoxProperty>::from_u32(0);
        let (value_pool, resolved_value_id) = main
            .material_value(live_palette_id, sampled_id, property_id)
            .unwrap();

        assert_eq!(
            value_pool.int_values().unwrap().get(resolved_value_id),
            Some(&2)
        );

        assert_eq!(main.palette(live_palette_id).unwrap().material_count(), 2);
    }

    #[test]
    fn release_object_rejects_an_unknown_id() {
        let mut main: VoxMain = VoxMain::default();
        let object_id = main.retain_object(unit_object("o")).unwrap();
        assert_eq!(main.release_object(object_id), Ok(()));

        assert_eq!(
            main.release_object(object_id),
            Err(Error::UnknownObject { object_id })
        );

        assert_eq!(
            main.release_palette(U32Id::<BVoxPalette>::from_u32(0)),
            Err(Error::UnknownPalette {
                palette_id: palette_id(0)
            })
        );
    }

    #[test]
    fn objects_with_build_volume_margin_validate_and_survive_gc() {
        let mut main: VoxMain = VoxMain::default();
        let a_id = main
            .retain_object(VoxObject::new("a".to_owned(), TyVector3U32::new(2, 1, 1)).unwrap())
            .unwrap();

        // `b` carries margin: a 5x5x5 build volume with one live voxel off the
        // origin, which the bounds rule allows.
        let mut object_b = VoxObject::new("b".to_owned(), TyVector3U32::new(5, 5, 5)).unwrap();
        let live_voxel_id = object_b.voxel_id(TyVector3U32::new(2, 3, 1)).unwrap();
        object_b.retain_voxel(live_voxel_id, &[]).unwrap();
        let b_id = main.retain_object(object_b).unwrap();
        assert_eq!(b_id, U32Id::from_u32(1));
        assert_eq!(main.validate(), Ok(()));

        // Release `a` and gc: `b` renumbers to 0, keeping its margin grid and
        // voxel.
        assert_eq!(main.release_object(a_id), Ok(()));
        main.gc().unwrap();
        let b0_id = U32Id::<BVoxObject>::from_u32(0);
        let object = main.object(b0_id).unwrap();
        assert_eq!(object.name(), "b");
        assert_eq!(object.bounds(), TyVector3U32::new(5, 5, 5));

        assert_eq!(
            object.live_extent(),
            Some((TyVector3U32::new(2, 3, 1), TyVector3U32::new(1, 1, 1)))
        );
    }

    /// Two layers referencing the same palette is legal and the layers do not
    /// merge, so `validate` accepts the shape and each layer resolves its own
    /// samples through it.
    #[test]
    fn two_layer_object_sharing_a_palette_gcs_and_resolves() {
        let mut main: VoxMain = VoxMain::default();
        let colors_id = main.retain_value_pool(
            VoxValuePool::vec_4_float(vec![[1.0, 0.0, 0.0, 1.0], [0.0, 1.0, 0.0, 1.0]]).unwrap(),
        );

        let metallic_id = main.retain_value_pool(VoxValuePool::float(vec![0.0, 1.0]).unwrap());

        let mut palette = VoxPalette::default();
        let color_id = palette
            .retain_property("baseColor".to_owned(), colors_id)
            .unwrap();

        let metal_id = palette
            .retain_property("metallic".to_owned(), metallic_id)
            .unwrap();

        let matte_red_id = palette
            .retain_material(vec![value_id(0), value_id(0)])
            .unwrap();

        let shiny_green_id = palette
            .retain_material(vec![value_id(1), value_id(1)])
            .unwrap();

        let live_palette_id = main.retain_palette(palette).unwrap();

        let mut object = VoxObject::new("o".to_owned(), TyVector3U32::new(2, 1, 1)).unwrap();

        // Two layers on the same palette; each voxel samples one material per
        // layer.
        let base_id = object.retain_layer(live_palette_id).unwrap();
        let overlay_id = object.retain_layer(live_palette_id).unwrap();
        let v0_id = object.voxel_id(TyVector3U32::new(0, 0, 0)).unwrap();
        let v1_id = object.voxel_id(TyVector3U32::new(1, 0, 0)).unwrap();
        object
            .retain_voxel(v0_id, &[matte_red_id, shiny_green_id])
            .unwrap();

        object
            .retain_voxel(v1_id, &[shiny_green_id, matte_red_id])
            .unwrap();

        main.retain_object(object).unwrap();

        assert_eq!(main.validate(), Ok(()));
        main.gc().unwrap();
        assert_eq!(main.validate(), Ok(()));

        // Resolve the base-layer material at v0: matte_red draws color id 0
        // (red) and metallic id 0 (0.0).
        let object = main.object(U32Id::<BVoxObject>::from_u32(0)).unwrap();
        let sampled_id = object.voxel_material(v0_id, base_id).unwrap();
        let (value_pool, resolved_value_id) = main
            .material_value(live_palette_id, sampled_id, color_id)
            .unwrap();

        assert_eq!(
            value_pool
                .vec_4_float_values()
                .unwrap()
                .get(resolved_value_id),
            Some(&[1.0, 0.0, 0.0, 1.0])
        );

        let (value_pool, resolved_value_id) = main
            .material_value(live_palette_id, sampled_id, metal_id)
            .unwrap();

        assert_eq!(
            value_pool.float_values().unwrap().get(resolved_value_id),
            Some(&0.0)
        );

        // The overlay layer at v0 samples shiny_green, drawing color id 1
        // (green), proving the two layers resolve independently.
        let overlay_sampled_id = object.voxel_material(v0_id, overlay_id).unwrap();
        let (value_pool, resolved_value_id) = main
            .material_value(live_palette_id, overlay_sampled_id, color_id)
            .unwrap();

        assert_eq!(
            value_pool
                .vec_4_float_values()
                .unwrap()
                .get(resolved_value_id),
            Some(&[0.0, 1.0, 0.0, 1.0])
        );
    }

    #[test]
    fn retain_palette_rejects_a_dangling_property_value_pool() {
        let mut main: VoxMain = VoxMain::default();
        let mut palette = VoxPalette::default();
        // The property references value-pool id 0, but the main holds no value
        // pools.
        let property_id = palette
            .retain_property("baseColor".to_owned(), value_pool_id(0))
            .unwrap();

        palette.retain_material(vec![value_id(0)]).unwrap();

        assert_eq!(
            main.retain_palette(palette),
            Err(Error::PropertyValuePoolRef {
                property_id,
                value_pool_id: value_pool_id(0),
            })
        );

        assert_eq!(main.palette_count(), 0);
    }

    #[test]
    fn retain_palette_rejects_a_material_value_id_not_in_the_value_pool() {
        let mut main = VoxMain::default();
        let ints_id = int_value_pool_id(&mut main, vec![0, 1]);
        let mut palette = VoxPalette::default();
        let property_id = palette.retain_property("v".to_owned(), ints_id).unwrap();

        // The value pool holds two values, but this material draws value id 2.
        let material_id = palette.retain_material(vec![value_id(2)]).unwrap();
        assert_eq!(
            main.retain_palette(palette),
            Err(Error::MaterialValueRef {
                property_id,
                material_id,
            })
        );

        assert_eq!(main.palette_count(), 0);
    }

    #[test]
    fn validate_reports_a_stale_value_id_after_a_missed_rewrite() {
        let mut main = VoxMain::default();
        let ints_id = int_value_pool_id(&mut main, vec![10, 20]);
        let mut palette = VoxPalette::default();
        let property_id = palette.retain_property("v".to_owned(), ints_id).unwrap();

        let live_material_id = palette.retain_material(vec![value_id(1)]).unwrap();
        let live_palette_id = main.retain_palette(palette).unwrap();
        main.validate().unwrap();

        // Release the drawn value directly, bypassing the in-use check
        // release_value_pool_value performs, so the material's cell holds a
        // stale id.
        let value_pool = main.state.value_pools.get_mut(ints_id).unwrap();

        value_pool.release_value_stable(value_id(1)).unwrap();

        assert_eq!(
            main.validate(),
            Err(Error::MaterialValue {
                palette_id: live_palette_id,
                property_id,
                material_id: live_material_id,
            })
        );
    }

    #[test]
    fn release_object_preserves_the_survivors_order() {
        let mut main: VoxMain = VoxMain::default();
        let a_id = main.retain_object(unit_object("a")).unwrap();
        main.retain_object(unit_object("b")).unwrap();
        main.retain_object(unit_object("c")).unwrap();

        // Releasing the first of three is the smallest case a swap-remove would
        // get wrong, listing "c" before "b".
        assert_eq!(main.release_object(a_id), Ok(()));
        let names: Vec<&str> = main.iter_objects().map(|(_, o)| o.name()).collect();
        assert_eq!(names, ["b", "c"]);

        // An object retained after the release recycles the freed id but
        // appends at the end of the order.
        let d_id = main.retain_object(unit_object("d")).unwrap();
        assert_eq!(d_id, a_id);
        let names: Vec<&str> = main.iter_objects().map(|(_, o)| o.name()).collect();
        assert_eq!(names, ["b", "c", "d"]);
    }

    #[test]
    fn release_palette_requires_detached_layers() {
        let mut main = VoxMain::default();
        let ints_id = int_value_pool_id(&mut main, vec![10, 20]);
        let a_id = main.retain_palette(two_material_palette(ints_id)).unwrap();
        let b_id = main.retain_palette(two_material_palette(ints_id)).unwrap();
        let c_id = main.retain_palette(two_material_palette(ints_id)).unwrap();

        // Two of the four layers draw `a_id`, so both must be released before
        // the palette.
        let mut object = VoxObject::new("o".to_owned(), TyVector3U32::new(2, 1, 1)).unwrap();
        let on_a_first_id = object.retain_layer(a_id).unwrap();
        let on_b_id = object.retain_layer(b_id).unwrap();
        let on_a_second_id = object.retain_layer(a_id).unwrap();
        let on_c_id = object.retain_layer(c_id).unwrap();

        // Each layer samples a different material per voxel, so a layer release
        // that drops the wrong sample column shows up below.
        let first_id = object.voxel_id(TyVector3U32::new(0, 0, 0)).unwrap();
        let second_id = object.voxel_id(TyVector3U32::new(1, 0, 0)).unwrap();
        object
            .retain_voxel(
                first_id,
                &[
                    material_id(0),
                    material_id(1),
                    material_id(0),
                    material_id(0),
                ],
            )
            .unwrap();

        object
            .retain_voxel(
                second_id,
                &[
                    material_id(1),
                    material_id(0),
                    material_id(1),
                    material_id(1),
                ],
            )
            .unwrap();

        let object_id = main.retain_object(object).unwrap();
        main.validate().unwrap();

        // The object's layers still reference `a_id`, so the release reports
        // it.
        assert_eq!(
            main.release_palette(a_id),
            Err(Error::PaletteInUse {
                palette_id: a_id,
                object_ids: vec![object_id],
            })
        );

        // Releasing both layers clears the way.
        assert_eq!(main.release_layer(object_id, on_a_first_id), Ok(()));
        assert_eq!(main.release_layer(object_id, on_a_second_id), Ok(()));
        assert_eq!(main.release_palette(a_id), Ok(()));
        main.validate().unwrap();

        // Both layers on `a_id` are gone and the survivors keep their order.
        assert_eq!(
            main.iter_palettes()
                .map(|(palette_id, _)| palette_id)
                .collect::<Vec<_>>(),
            [b_id, c_id]
        );

        let object_ref = main.object(object_id).unwrap();
        assert_eq!(
            object_ref.iter_layers().collect::<Vec<_>>(),
            [(on_b_id, b_id), (on_c_id, c_id)]
        );

        // Each surviving layer kept its own samples.
        assert_eq!(
            object_ref.voxel_material(first_id, on_b_id),
            Some(material_id(1))
        );

        assert_eq!(
            object_ref.voxel_material(second_id, on_b_id),
            Some(material_id(0))
        );

        assert_eq!(
            object_ref.voxel_material(first_id, on_c_id),
            Some(material_id(0))
        );

        assert_eq!(
            object_ref.voxel_material(second_id, on_c_id),
            Some(material_id(1))
        );

        main.gc().unwrap();
        main.validate().unwrap();
    }

    #[test]
    fn release_hierarchy_node_preserves_the_survivors_order() {
        let mut main: VoxMain = VoxMain::default();
        let a_id = main
            .retain_hierarchy_node(VoxHierarchyNode::default())
            .unwrap();

        let b_id = main
            .retain_hierarchy_node(VoxHierarchyNode::default())
            .unwrap();

        let c_id = main
            .retain_hierarchy_node(VoxHierarchyNode::default())
            .unwrap();

        // Releasing the first of three is the smallest case a swap-remove would
        // get wrong, listing `c_id` before `b_id`.
        assert_eq!(main.release_hierarchy_node(a_id), Ok(()));
        assert_eq!(
            main.iter_hierarchy_nodes()
                .map(|(node_id, _)| node_id)
                .collect::<Vec<_>>(),
            [b_id, c_id]
        );
    }

    #[test]
    fn move_object_reorders_the_listing_and_validates() {
        let mut main: VoxMain = VoxMain::default();
        let a_id = main.retain_object(unit_object("a")).unwrap();
        let b_id = main.retain_object(unit_object("b")).unwrap();
        main.retain_object(unit_object("c")).unwrap();

        assert_eq!(main.move_object(a_id, 2), Ok(()));
        let names: Vec<&str> = main.iter_objects().map(|(_, o)| o.name()).collect();
        assert_eq!(names, ["b", "c", "a"]);

        // An out-of-range index and an unknown id are rejected.
        assert_eq!(
            main.move_object(a_id, 3),
            Err(Error::IndexPastCount { index: 3, count: 3 })
        );

        main.release_object(b_id).unwrap();

        assert_eq!(
            main.move_object(b_id, 0),
            Err(Error::UnknownObject { object_id: b_id })
        );

        let names: Vec<&str> = main.iter_objects().map(|(_, o)| o.name()).collect();
        assert_eq!(names, ["c", "a"]);
    }

    #[test]
    fn move_palette_reorders_the_listing_and_validates() {
        let mut main: VoxMain = VoxMain::default();
        let a_id = main.retain_palette(bare_palette()).unwrap();
        let b_id = main.retain_palette(bare_palette()).unwrap();

        assert_eq!(main.move_palette(b_id, 0), Ok(()));

        assert_eq!(
            main.iter_palettes()
                .map(|(palette_id, _)| palette_id)
                .collect::<Vec<_>>(),
            [b_id, a_id]
        );

        // An out-of-range index and an unknown id are rejected.
        assert_eq!(
            main.move_palette(b_id, 2),
            Err(Error::IndexPastCount { index: 2, count: 2 })
        );

        assert_eq!(
            main.move_palette(U32Id::from_u32(9), 0),
            Err(Error::UnknownPalette {
                palette_id: palette_id(9)
            })
        );
    }

    #[test]
    fn move_value_pool_reorders_the_listing_and_validates() {
        let mut main = VoxMain::default();
        let a_id = int_value_pool_id(&mut main, vec![1]);
        let b_id = int_value_pool_id(&mut main, vec![2]);

        assert_eq!(main.move_value_pool(b_id, 0), Ok(()));

        assert_eq!(
            main.iter_value_pools()
                .map(|(value_pool_id, _)| value_pool_id)
                .collect::<Vec<_>>(),
            [b_id, a_id]
        );

        // An out-of-range index and an unknown id are rejected.
        assert_eq!(
            main.move_value_pool(b_id, 2),
            Err(Error::IndexPastCount { index: 2, count: 2 })
        );

        assert_eq!(
            main.move_value_pool(U32Id::from_u32(9), 0),
            Err(Error::UnknownValuePool {
                value_pool_id: value_pool_id(9)
            })
        );
    }

    #[test]
    fn release_value_pool_value_requires_undrawn_and_repoint_clears_the_way() {
        let mut main = VoxMain::default();
        let ints_id = int_value_pool_id(&mut main, vec![10, 20, 30]);

        // Two palettes draw the doomed value, so both must be repointed.
        let (a, _) = one_material_palette(ints_id, 0);
        let a_id = main.retain_palette(a).unwrap();

        let mut b = VoxPalette::default();
        let b_property_id = b.retain_property("v".to_owned(), ints_id).unwrap();

        let b_doomed_id = b.retain_material(vec![value_id(0)]).unwrap();
        let b_last_id = b.retain_material(vec![value_id(2)]).unwrap();
        let b_id = main.retain_palette(b).unwrap();
        main.validate().unwrap();

        // Both palettes still draw the value, so the release reports them.
        assert_eq!(
            main.release_value_pool_value(ints_id, value_id(0)),
            Err(Error::ValuePoolValueInUse {
                value_id: value_id(0),
                palette_ids: vec![a_id, b_id],
            })
        );

        // Repointing every drawing cell onto 30 clears the way. Releasing the
        // first of three is then the smallest case a swap-remove would get
        // wrong, listing 30 before 20.
        assert_eq!(
            main.repoint_value_pool_value(ints_id, value_id(0), value_id(2)),
            Ok(())
        );

        assert_eq!(main.release_value_pool_value(ints_id, value_id(0)), Ok(()));

        // Every cell that drew 10 now draws 30, and the survivors keep their
        // order and ids.
        let a_property_id = U32Id::<BVoxProperty>::from_u32(0);
        let a_material_id = U32Id::<BVoxMaterial>::from_u32(0);
        assert_eq!(
            main.palette(a_id)
                .unwrap()
                .value_id(a_material_id, a_property_id),
            Some(value_id(2))
        );

        let b_ref = main.palette(b_id).unwrap();
        assert_eq!(
            b_ref.value_id(b_doomed_id, b_property_id),
            Some(value_id(2))
        );

        assert_eq!(b_ref.value_id(b_last_id, b_property_id), Some(value_id(2)));

        assert_eq!(
            main.value_pool(ints_id),
            Some(&VoxValuePool::int(vec![20, 30]).unwrap())
        );

        main.validate().unwrap();

        // An id not the value pool's, a released id, and an unknown value pool
        // all reject, on the release and the repoint alike.
        assert_eq!(
            main.release_value_pool_value(ints_id, value_id(9)),
            Err(Error::UnknownValuePoolValue {
                value_id: value_id(9)
            })
        );

        assert_eq!(
            main.release_value_pool_value(ints_id, value_id(0)),
            Err(Error::UnknownValuePoolValue {
                value_id: value_id(0)
            })
        );

        assert_eq!(
            main.release_value_pool_value(U32Id::from_u32(9), value_id(1)),
            Err(Error::UnknownValuePool {
                value_pool_id: value_pool_id(9)
            })
        );

        assert_eq!(
            main.repoint_value_pool_value(ints_id, value_id(9), value_id(1)),
            Err(Error::UnknownValuePoolValue {
                value_id: value_id(9)
            })
        );

        assert_eq!(
            main.repoint_value_pool_value(ints_id, value_id(1), value_id(0)),
            Err(Error::UnknownValuePoolValue {
                value_id: value_id(0)
            })
        );

        assert_eq!(
            main.repoint_value_pool_value(U32Id::from_u32(9), value_id(1), value_id(2)),
            Err(Error::UnknownValuePool {
                value_pool_id: value_pool_id(9)
            })
        );

        main.validate().unwrap();
    }

    #[test]
    fn a_retained_value_lands_in_one_cell() {
        let mut main = VoxMain::default();
        let ints_id = int_value_pool_id(&mut main, vec![10, 20]);
        let a_id = main.retain_palette(two_material_palette(ints_id)).unwrap();
        let b_id = main.retain_palette(two_material_palette(ints_id)).unwrap();

        let thirty_id = main.retain_int_value(ints_id, 30).unwrap();

        assert_eq!(
            main.value_pool(ints_id),
            Some(&VoxValuePool::int(vec![10, 20, 30]).unwrap())
        );

        let property_id = U32Id::<BVoxProperty>::from_u32(0);
        assert_eq!(
            main.set_material_value(a_id, material_id(1), property_id, thirty_id),
            Ok(())
        );

        // Palette b shares the value pool and keeps its cells.
        let a = main.palette(a_id).unwrap();
        assert_eq!(a.value_id(material_id(0), property_id), Some(value_id(0)));
        assert_eq!(a.value_id(material_id(1), property_id), Some(thirty_id));

        let b = main.palette(b_id).unwrap();
        assert_eq!(b.value_id(material_id(1), property_id), Some(value_id(1)));

        main.validate().unwrap();
    }

    #[test]
    fn value_setters_reject_without_changing_state() {
        let mut main = VoxMain::default();
        let ints_id = int_value_pool_id(&mut main, vec![10, 20]);

        // Another value pool holds a value 2, which the ints lack.
        int_value_pool_id(&mut main, vec![1, 2, 3]);

        let a_id = main.retain_palette(two_material_palette(ints_id)).unwrap();
        let property_id = U32Id::<BVoxProperty>::from_u32(0);

        assert_eq!(
            main.retain_int_value(value_pool_id(9), 30),
            Err(Error::UnknownValuePool {
                value_pool_id: value_pool_id(9)
            })
        );

        assert_eq!(
            main.retain_float_value(ints_id, 0.5),
            Err(Error::RetainedValueKind)
        );

        assert_eq!(
            main.retain_int_value(ints_id, 1 << 53),
            Err(Error::MalformedRetainedValue)
        );

        assert_eq!(
            main.set_material_value(palette_id(9), material_id(0), property_id, value_id(1)),
            Err(Error::UnknownPalette {
                palette_id: palette_id(9)
            })
        );

        assert_eq!(
            main.set_material_value(a_id, material_id(9), property_id, value_id(1)),
            Err(Error::UnknownMaterial {
                material_id: material_id(9)
            })
        );

        let unknown_property_id = U32Id::<BVoxProperty>::from_u32(9);
        assert_eq!(
            main.set_material_value(a_id, material_id(0), unknown_property_id, value_id(1)),
            Err(Error::UnknownProperty {
                property_id: unknown_property_id
            })
        );

        // Value 2 lies in the other value pool, not the property's.
        assert_eq!(
            main.set_material_value(a_id, material_id(0), property_id, value_id(2)),
            Err(Error::UnknownValuePoolValue {
                value_id: value_id(2)
            })
        );

        assert_eq!(
            main.value_pool(ints_id),
            Some(&VoxValuePool::int(vec![10, 20]).unwrap())
        );

        assert_eq!(
            main.palette(a_id)
                .unwrap()
                .value_id(material_id(0), property_id),
            Some(value_id(0))
        );

        main.validate().unwrap();
    }

    #[test]
    fn gc_after_moves_renumbers_to_listing_order() {
        let mut main = VoxMain::default();
        let ints_id = int_value_pool_id(&mut main, vec![1, 2]);
        let mut palette = VoxPalette::default();
        let property_id = palette.retain_property("v".to_owned(), ints_id).unwrap();

        let one_id = palette.retain_material(vec![value_id(0)]).unwrap();
        let two_id = palette.retain_material(vec![value_id(1)]).unwrap();
        let palette_id = main.retain_palette(palette).unwrap();
        let object_a_id = main.retain_object(unit_object("a")).unwrap();
        let object_b_id = main.retain_object(unit_object("b")).unwrap();
        main.validate().unwrap();

        // List the value holding 2 first and object b first.
        main.reorder_value_pool(ints_id, &[value_id(1), value_id(0)])
            .unwrap();

        main.move_object(object_b_id, 0).unwrap();
        main.validate().unwrap();

        let remap = main.gc().unwrap();
        main.validate().unwrap();

        // Everything renumbers to listing order: the value holding 2 is now id
        // 0, object b is id 0, and every id equals its listing index.
        let names: Vec<&str> = main.iter_objects().map(|(_, o)| o.name()).collect();
        assert_eq!(names, ["b", "a"]);
        assert_eq!(remap.objects.new_id(object_b_id), Some(U32Id::from_u32(0)));
        assert_eq!(remap.objects.new_id(object_a_id), Some(U32Id::from_u32(1)));

        assert_eq!(
            main.iter_objects()
                .map(|(object_id, _)| object_id)
                .collect::<Vec<_>>(),
            [U32Id::from_u32(0), U32Id::from_u32(1)]
        );

        // The value remap is indexed by the value pool's old id. The value
        // holding 2 moved from id 1 to id 0.
        assert_eq!(
            remap.value_pool_values[ints_id.to_usize_id()].new_id(value_id(1)),
            Some(value_id(0))
        );

        assert_eq!(
            remap.value_pool_values[ints_id.to_usize_id()].new_id(value_id(0)),
            Some(value_id(1))
        );

        let value_pool = main.value_pool(ints_id).unwrap();
        assert_eq!(value_pool.int_values().unwrap().get(value_id(0)), Some(&2));

        assert_eq!(value_pool.int_values().unwrap().get(value_id(1)), Some(&1));

        assert_eq!(
            value_pool.iter_value_ids().collect::<Vec<_>>(),
            [value_id(0), value_id(1)]
        );

        // The material cells followed the value renumbering, so each still
        // resolves to its number.
        let palette_ref = main.palette(palette_id).unwrap();
        assert_eq!(palette_ref.value_id(one_id, property_id), Some(value_id(1)));
        assert_eq!(palette_ref.value_id(two_id, property_id), Some(value_id(0)));
    }

    #[test]
    fn gc_after_a_value_pool_move_relabels_value_pools_and_each_value_pool_s_values() {
        let mut main = VoxMain::default();
        let first_value_pool_id = int_value_pool_id(&mut main, vec![10, 20]);
        let second_value_pool_id = int_value_pool_id(&mut main, vec![30, 40, 50]);

        let mut palette = VoxPalette::default();
        // Both properties come before the material, so neither is back-filled.
        let first_id = palette
            .retain_property("first".to_owned(), first_value_pool_id)
            .unwrap();

        let second_id = palette
            .retain_property("second".to_owned(), second_value_pool_id)
            .unwrap();

        let live_material_id = palette
            .retain_material(vec![value_id(1), value_id(0)])
            .unwrap();

        let palette_id = main.retain_palette(palette).unwrap();
        main.validate().unwrap();

        // Move the second value pool ahead of the first, so the value-pool
        // relabel is not the identity, and give the two value pools different
        // value permutations, so a cell relabeled through the wrong value
        // pool's remap lands on the wrong value.
        main.move_value_pool(second_value_pool_id, 0).unwrap();

        main.reorder_value_pool(first_value_pool_id, &[value_id(1), value_id(0)])
            .unwrap();

        main.reorder_value_pool(
            second_value_pool_id,
            &[value_id(2), value_id(0), value_id(1)],
        )
        .unwrap();

        main.validate().unwrap();

        let remap = main.gc().unwrap();
        main.validate().unwrap();

        // The value pools renumber to listing order, so the moved value pool is
        // now id 0.
        assert_eq!(
            remap.value_pools.new_id(second_value_pool_id),
            Some(value_pool_id(0))
        );

        assert_eq!(
            remap.value_pools.new_id(first_value_pool_id),
            Some(value_pool_id(1))
        );

        assert_eq!(
            main.iter_value_pools()
                .map(|(value_pool_id, _)| value_pool_id)
                .collect::<Vec<_>>(),
            [value_pool_id(0), value_pool_id(1)]
        );

        // Each value pool's value remap is keyed by that value pool's pre-gc
        // id, which is the id the moved value pool held before the relabel
        // above.
        assert_eq!(
            remap.value_pool_values[first_value_pool_id.to_usize_id()].new_id(value_id(1)),
            Some(value_id(0))
        );

        assert_eq!(
            remap.value_pool_values[second_value_pool_id.to_usize_id()].new_id(value_id(2)),
            Some(value_id(0))
        );

        // Every property followed the value-pool renumbering.
        let palette_ref = main.palette(palette_id).unwrap();
        assert_eq!(
            palette_ref.property(first_id).unwrap().value_pool_id,
            value_pool_id(1)
        );

        assert_eq!(
            palette_ref.property(second_id).unwrap().value_pool_id,
            value_pool_id(0)
        );

        // The material still reads the same two numbers, through the relabeled
        // value-pool ids and the relabeled cells.
        let (value_pool_ref, resolved_value_id) = main
            .material_value(palette_id, live_material_id, first_id)
            .unwrap();

        assert_eq!(
            value_pool_ref.int_values().unwrap().get(resolved_value_id),
            Some(&20)
        );

        let (value_pool_ref, resolved_value_id) = main
            .material_value(palette_id, live_material_id, second_id)
            .unwrap();

        assert_eq!(
            value_pool_ref.int_values().unwrap().get(resolved_value_id),
            Some(&30)
        );
    }

    #[test]
    fn object_methods_edit_an_inserted_object() {
        let mut main = VoxMain::default();
        let ints_id = int_value_pool_id(&mut main, vec![1, 2]);
        let palette_id = main.retain_palette(two_material_palette(ints_id)).unwrap();
        let object_id = main.retain_object(unit_object("o")).unwrap();

        // retain_layer_filled back-fills the live voxel with the default material.
        let base_id = main
            .retain_layer_filled(object_id, palette_id, material_id(0))
            .unwrap();

        assert_eq!(
            main.object(object_id)
                .unwrap()
                .voxel_material(voxel_id(0), base_id),
            Some(material_id(0))
        );

        // retain_voxel swaps the sample; a material beyond the layer's palette
        // is rejected.
        main.retain_voxel(object_id, voxel_id(0), &[material_id(1)])
            .unwrap();

        assert_eq!(
            main.object(object_id)
                .unwrap()
                .voxel_material(voxel_id(0), base_id),
            Some(material_id(1))
        );

        assert_eq!(
            main.retain_voxel(object_id, voxel_id(0), &[material_id(9)]),
            Err(Error::LayerSampleMaterial {
                layer_id: base_id,
                voxel_id: voxel_id(0),
                material_id: material_id(9),
            })
        );

        // The remaining methods address the object by id.
        let overlay_id = main
            .retain_layer_filled(object_id, palette_id, material_id(1))
            .unwrap();

        main.move_layer(object_id, overlay_id, 0).unwrap();

        assert_eq!(
            main.object(object_id)
                .unwrap()
                .iter_layers()
                .map(|(layer_id, _)| layer_id)
                .collect::<Vec<_>>(),
            [overlay_id, base_id]
        );

        main.release_layer(object_id, overlay_id).unwrap();

        main.set_object_origin(object_id, TyVector3I32::new(1, 2, 3))
            .unwrap();

        assert_eq!(
            main.object(object_id).unwrap().origin(),
            TyVector3I32::new(1, 2, 3)
        );

        main.release_voxel(object_id, voxel_id(0)).unwrap();
        assert_eq!(main.object(object_id).unwrap().live_count(), 0);
        main.validate().unwrap();
    }

    #[test]
    fn object_methods_reject_bad_ids() {
        let mut main = VoxMain::default();
        let ints_id = int_value_pool_id(&mut main, vec![1, 2]);
        let live_palette_id = main.retain_palette(two_material_palette(ints_id)).unwrap();
        let object_id = main.retain_object(unit_object("o")).unwrap();

        let ghost_id = U32Id::<BVoxObject>::from_u32(9);
        assert_eq!(
            main.retain_layer(ghost_id, live_palette_id),
            Err(Error::UnknownObject {
                object_id: ghost_id
            })
        );

        assert_eq!(
            main.retain_layer(object_id, palette_id(9)),
            Err(Error::UnknownPalette {
                palette_id: palette_id(9)
            })
        );

        assert_eq!(
            main.retain_layer_filled(object_id, live_palette_id, material_id(9)),
            Err(Error::UnknownMaterial {
                material_id: material_id(9)
            })
        );

        assert_eq!(
            main.retain_voxel(object_id, voxel_id(9), &[]),
            Err(Error::UnknownVoxel {
                voxel_id: voxel_id(9)
            })
        );

        assert_eq!(
            main.retain_voxel(object_id, voxel_id(0), &[material_id(0)]),
            Err(Error::SampleArity {
                samples: 1,
                layers: 0
            })
        );

        assert_eq!(
            main.release_layer(object_id, U32Id::<BVoxLayer>::from_u32(9)),
            Err(Error::UnknownLayer {
                layer_id: U32Id::from_u32(9)
            })
        );

        assert_eq!(main.object(object_id).unwrap().layer_count(), 0);
        main.validate().unwrap();
    }

    #[test]
    fn palette_methods_edit_an_inserted_palette() {
        let mut main = VoxMain::default();
        let ints_id = int_value_pool_id(&mut main, vec![10, 20]);
        let (palette, first_id) = one_material_palette(ints_id, 0);

        let palette_id = main.retain_palette(palette).unwrap();

        // retain_property_filled back-fills the existing material with the default.
        let tag_id = main
            .retain_property_filled(palette_id, "tag".to_owned(), ints_id, value_id(1))
            .unwrap();

        assert_eq!(
            main.palette(palette_id).unwrap().value_id(first_id, tag_id),
            Some(value_id(1))
        );

        // retain_material takes one value id per property, each within its
        // value pool.
        let second_id = main
            .retain_material(palette_id, vec![value_id(1), value_id(0)])
            .unwrap();

        assert_eq!(
            main.palette(palette_id)
                .unwrap()
                .value_id(second_id, tag_id),
            Some(value_id(0))
        );

        main.release_property(palette_id, tag_id).unwrap();
        assert_eq!(main.palette(palette_id).unwrap().property_count(), 1);
        main.validate().unwrap();
    }

    #[test]
    fn palette_methods_reject_bad_ids() {
        let mut main = VoxMain::default();
        let ints_id = int_value_pool_id(&mut main, vec![10, 20]);
        let (palette, _) = one_material_palette(ints_id, 0);

        let palette_id = main.retain_palette(palette).unwrap();

        let ghost_id = U32Id::<BVoxPalette>::from_u32(9);
        assert_eq!(
            main.retain_property(ghost_id, "tag".to_owned(), ints_id),
            Err(Error::UnknownPalette {
                palette_id: ghost_id
            })
        );

        assert_eq!(
            main.retain_property(palette_id, "tag".to_owned(), value_pool_id(9)),
            Err(Error::UnknownValuePool {
                value_pool_id: value_pool_id(9)
            })
        );

        assert_eq!(
            main.retain_property_filled(palette_id, "tag".to_owned(), ints_id, value_id(9)),
            Err(Error::UnknownValuePoolValue {
                value_id: value_id(9)
            })
        );

        assert_eq!(
            main.retain_property(palette_id, "v".to_owned(), ints_id),
            Err(Error::DuplicatePropertyName {
                name: "v".to_owned()
            })
        );

        // A wrong arity and a value outside the property's value pool are
        // rejected.
        assert_eq!(
            main.retain_material(palette_id, vec![]),
            Err(Error::MaterialValueArity {
                values: 0,
                properties: 1
            })
        );

        assert_eq!(
            main.retain_material(palette_id, vec![value_id(9)]),
            Err(Error::UnknownValuePoolValue {
                value_id: value_id(9)
            })
        );

        assert_eq!(
            main.release_property(palette_id, U32Id::<BVoxProperty>::from_u32(9)),
            Err(Error::UnknownProperty {
                property_id: U32Id::from_u32(9)
            })
        );

        assert_eq!(main.palette(palette_id).unwrap().material_count(), 1);
        main.validate().unwrap();
    }

    #[test]
    fn retain_hierarchy_node_rejects_a_dangling_child_object() {
        let mut main: VoxMain = VoxMain::default();
        assert_eq!(
            main.retain_hierarchy_node(node_with_objects(vec![U32Id::from_u32(9)])),
            Err(Error::UnknownObject {
                object_id: U32Id::from_u32(9)
            })
        );

        assert_eq!(main.hierarchy_node_count(), 0);
    }

    #[test]
    fn release_material_can_empty_a_palette() {
        let mut main = VoxMain::default();
        let ints_id = int_value_pool_id(&mut main, vec![10]);
        let (palette, only_id) = one_material_palette(ints_id, 0);

        let palette_id = main.retain_palette(palette).unwrap();

        // No live voxel samples the material, so even the last one releases and
        // the palette empties.
        assert_eq!(main.release_material(palette_id, only_id), Ok(()));
        assert_eq!(main.palette(palette_id).unwrap().material_count(), 0);
        assert_eq!(main.validate(), Ok(()));

        // An unknown material still rejects.
        assert_eq!(
            main.release_material(palette_id, material_id(1)),
            Err(Error::UnknownMaterial {
                material_id: material_id(1)
            })
        );
    }

    /// Everything the readers expose, rendered so a half-applied mutation
    /// inside an entity shows up. The main's debug rendering shows every entity
    /// by id, the roots, and the ext. Each top-level id pool's rendering adds
    /// the released ids it queues for reuse.
    fn snapshot(main: &VoxMain) -> String {
        let mut out = format!("{main:?}");

        out += &format!(
            "|ids {:?} {:?} {:?} {:?}",
            main.state.value_pools.ids(),
            main.state.palettes.ids(),
            main.state.objects.ids(),
            main.state.hierarchy_nodes.ids()
        );

        for (value_pool_id, value_pool) in main.iter_value_pools() {
            out += &format!("|value pool {value_pool_id:?} {:?}", value_pool.values());
        }

        for (palette_id, palette) in main.iter_palettes() {
            let properties: Vec<_> = palette.iter_properties().collect();
            out += &format!("|palette {palette_id:?} {properties:?}");

            for material_id in palette.iter_materials() {
                let row: Vec<_> = palette
                    .iter_properties()
                    .map(|(property_id, _)| palette.value_id(material_id, property_id))
                    .collect();
                out += &format!("|material {material_id:?} {row:?}");
            }
        }

        for (object_id, object) in main.iter_objects() {
            let live: Vec<_> = object.iter_live().collect();
            out += &format!(
                "|object {object_id:?} {} {:?} {:?} {live:?}",
                object.name(),
                object.bounds(),
                object.origin()
            );

            for (layer_id, palette_id) in object.iter_layers() {
                let samples: Vec<_> = object
                    .iter_live_samples(layer_id)
                    .expect("an iterated layer is one of the object's")
                    .collect();

                out += &format!("|layer {layer_id:?} {palette_id:?} {samples:?}");
            }
        }

        for (node_id, node) in main.iter_hierarchy_nodes() {
            out += &format!("|node {node_id:?} {node:?}");
        }

        out
    }

    /// Applies a mutation expected to fail and asserts every reader-visible
    /// value is byte-for-byte unchanged.
    fn assert_rejects_unchanged<T>(
        main: &mut VoxMain,
        mutate: impl FnOnce(&mut VoxMain) -> Result<T>,
    ) {
        let before = snapshot(main);
        assert!(mutate(main).is_err());
        assert_eq!(snapshot(main), before);
    }

    #[test]
    fn rejected_mutations_change_nothing() {
        let mut main = VoxMain::default();
        let ints_id = int_value_pool_id(&mut main, vec![10, 20]);
        let live_palette_id = main.retain_palette(two_material_palette(ints_id)).unwrap();
        let object_id = main.retain_object(unit_object("o")).unwrap();
        let layer_id = main
            .retain_layer_filled(object_id, live_palette_id, material_id(0))
            .unwrap();

        let live_node_id = main
            .retain_hierarchy_node(node_with_objects(vec![object_id]))
            .unwrap();

        main.push_root_hierarchy_node_id(live_node_id).unwrap();

        main.retain_voxel(object_id, voxel_id(0), &[material_id(1)])
            .unwrap();

        main.validate().unwrap();

        // Insertions.
        assert_rejects_unchanged(&mut main, |s| {
            let (palette, _) = one_material_palette(value_pool_id(9), 0);

            s.retain_palette(palette)
        });

        assert_rejects_unchanged(&mut main, |s| {
            let mut bad = unit_object("bad");
            bad.retain_layer_filled(palette_id(9), material_id(0));
            s.retain_object(bad)
        });

        assert_rejects_unchanged(&mut main, |s| {
            s.retain_hierarchy_node(node_with_children(vec![node_id(9)]))
        });

        assert_rejects_unchanged(&mut main, |s| {
            // The two batch nodes reference each other by prospective id.
            s.retain_hierarchy_nodes(vec![
                node_with_children(vec![node_id(2)]),
                node_with_children(vec![node_id(1)]),
            ])
        });

        assert_rejects_unchanged(&mut main, |s| s.retain_float_value(ints_id, 0.5));

        // Root setters.
        assert_rejects_unchanged(&mut main, |s| s.push_root_hierarchy_node_id(node_id(9)));
        assert_rejects_unchanged(&mut main, |s| s.push_root_hierarchy_node_id(live_node_id));

        assert_rejects_unchanged(&mut main, |s| {
            s.set_root_hierarchy_node_ids(vec![live_node_id, live_node_id])
        });

        assert_rejects_unchanged(&mut main, |s| {
            s.set_root_hierarchy_node_ids(vec![node_id(9)])
        });

        // Moves and reorders.
        assert_rejects_unchanged(&mut main, |s| s.move_object(object_id, 1));
        assert_rejects_unchanged(&mut main, |s| s.move_palette(palette_id(9), 0));
        assert_rejects_unchanged(&mut main, |s| s.move_value_pool(ints_id, 1));

        assert_rejects_unchanged(&mut main, |s| s.reorder_value_pool(ints_id, &[value_id(0)]));

        // Object edits.
        assert_rejects_unchanged(&mut main, |s| s.retain_layer(object_id, palette_id(9)));

        assert_rejects_unchanged(&mut main, |s| {
            s.retain_layer_filled(object_id, live_palette_id, material_id(9))
        });

        assert_rejects_unchanged(&mut main, |s| {
            s.retain_voxel(object_id, voxel_id(0), &[material_id(9)])
        });

        assert_rejects_unchanged(&mut main, |s| {
            s.retain_voxel(object_id, voxel_id(9), &[material_id(0)])
        });

        assert_rejects_unchanged(&mut main, |s| s.retain_voxel(object_id, voxel_id(0), &[]));
        assert_rejects_unchanged(&mut main, |s| s.release_voxel(object_id, voxel_id(9)));

        assert_rejects_unchanged(&mut main, |s| {
            s.release_layer(object_id, U32Id::from_u32(9))
        });

        assert_rejects_unchanged(&mut main, |s| s.move_layer(object_id, layer_id, 1));

        assert_rejects_unchanged(&mut main, |s| {
            s.set_object_origin(U32Id::from_u32(9), TyVector3I32::new(0, 0, 0))
        });

        // Palette edits.
        assert_rejects_unchanged(&mut main, |s| {
            s.retain_property(live_palette_id, "v".to_owned(), ints_id)
        });

        assert_rejects_unchanged(&mut main, |s| {
            s.retain_property_filled(live_palette_id, "w".to_owned(), ints_id, value_id(9))
        });

        assert_rejects_unchanged(&mut main, |s| {
            s.retain_material(live_palette_id, vec![value_id(9)])
        });

        assert_rejects_unchanged(&mut main, |s| {
            s.release_property(live_palette_id, U32Id::from_u32(9))
        });

        assert_rejects_unchanged(&mut main, |s| {
            s.set_material_value(
                live_palette_id,
                material_id(0),
                U32Id::from_u32(0),
                value_id(9),
            )
        });

        // Releases of unknown ids.
        assert_rejects_unchanged(&mut main, |s| s.release_object(U32Id::from_u32(9)));
        assert_rejects_unchanged(&mut main, |s| s.release_palette(palette_id(9)));
        assert_rejects_unchanged(&mut main, |s| s.release_hierarchy_node(node_id(9)));
        assert_rejects_unchanged(&mut main, |s| s.release_value_pool(value_pool_id(9)));

        assert_rejects_unchanged(&mut main, |s| {
            s.release_material(live_palette_id, material_id(9))
        });

        assert_rejects_unchanged(&mut main, |s| {
            s.release_value_pool_value(ints_id, value_id(9))
        });

        // Releases of referenced entities.
        assert_rejects_unchanged(&mut main, |s| s.release_object(object_id));
        assert_rejects_unchanged(&mut main, |s| s.release_palette(live_palette_id));
        assert_rejects_unchanged(&mut main, |s| s.release_hierarchy_node(live_node_id));
        assert_rejects_unchanged(&mut main, |s| s.release_value_pool(ints_id));

        assert_rejects_unchanged(&mut main, |s| {
            s.release_material(live_palette_id, material_id(1))
        });

        assert_rejects_unchanged(&mut main, |s| {
            s.release_value_pool_value(ints_id, value_id(0))
        });

        // Repaints and repoints of unknown ids.
        assert_rejects_unchanged(&mut main, |s| {
            s.repaint_materials(
                live_palette_id,
                &HashMap::from([(material_id(0), material_id(9))]),
            )
        });

        assert_rejects_unchanged(&mut main, |s| {
            s.repoint_value_pool_value(ints_id, value_id(0), value_id(9))
        });

        main.validate().unwrap();
    }

    /// A deterministic linear-congruential generator, so the operation sequence
    /// needs no randomness dependency and replays exactly.
    struct Lcg(u64);

    impl Lcg {
        fn next(&mut self) -> u64 {
            self.0 = self
                .0
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);

            self.0 >> 33
        }

        /// A value in `[0, bound)`.
        fn below(&mut self, bound: usize) -> usize {
            (self.next() % bound as u64) as usize
        }

        /// A `u32` in `[0, bound)`.
        fn below_u32(&mut self, bound: u32) -> u32 {
            u32::try_from(self.next() % u64::from(bound))
                .expect("the remainder is below a u32 bound")
        }
    }

    /// Applies one operation drawn from `rng`. Ids come from a small range so
    /// calls hit live and dead entities alike, and every `Result` is dropped:
    /// the property under test is that no success breaks the main.
    fn apply_random_operation(main: &mut VoxMain, rng: &mut Lcg) {
        let wild_value_pool_id = value_pool_id(rng.below_u32(6));
        let wild_palette_id = palette_id(rng.below_u32(6));
        let wild_object_id = U32Id::<BVoxObject>::from_u32(rng.below_u32(6));
        let wild_node_id = node_id(rng.below_u32(8));
        let wild_material_id = material_id(rng.below_u32(4));
        let wild_value_id = value_id(rng.below_u32(4));
        match rng.below(26) {
            0 => {
                let values = (0..1 + rng.below(3)).map(|v| v as i64).collect();
                main.retain_value_pool(VoxValuePool::int(values).unwrap());
            }

            1 => {
                let mut palette = VoxPalette::default();
                for index in 0..rng.below(3) {
                    let _ = palette.retain_property_filled(
                        format!("p{index}"),
                        wild_value_pool_id,
                        wild_value_id,
                    );
                }

                for _ in 0..1 + rng.below(2) {
                    let row = (0..palette.property_count())
                        .map(|_| value_id(rng.below_u32(4)))
                        .collect();
                    let _ = palette.retain_material(row);
                }

                let _ = main.retain_palette(palette);
            }

            2 => {
                let bounds = TyVector3U32::new(1 + rng.below_u32(2), 1 + rng.below_u32(2), 1);
                let mut object = VoxObject::new(String::new(), bounds).unwrap();
                if rng.below(2) == 0 {
                    object.retain_layer_filled(wild_palette_id, wild_material_id);
                }

                let sample_ids: Vec<_> = (0..object.layer_count())
                    .map(|_| material_id(rng.below_u32(4)))
                    .collect();

                let _ = object.retain_voxel(voxel_id(rng.below_u32(4)), &sample_ids);
                let _ = main.retain_object(object);
            }

            3 => {
                let _ = main.retain_hierarchy_node(VoxHierarchyNode {
                    kind: VoxHierarchyNodeKind::Node {
                        child_node_ids: (0..rng.below(3))
                            .map(|_| node_id(rng.below_u32(8)))
                            .collect(),
                        child_object_ids: (0..rng.below(2))
                            .map(|_| U32Id::from_u32(rng.below_u32(6)))
                            .collect(),
                    },
                    ..VoxHierarchyNode::default()
                });
            }

            4 => {
                let nodes = (0..1 + rng.below(3))
                    .map(|_| {
                        node_with_children(
                            (0..rng.below(3))
                                .map(|_| node_id(rng.below_u32(10)))
                                .collect(),
                        )
                    })
                    .collect();

                let _ = main.retain_hierarchy_nodes(nodes);
            }

            5 => {
                let _ = main.push_root_hierarchy_node_id(wild_node_id);
            }

            6 => {
                let root_ids = (0..rng.below(3))
                    .map(|_| node_id(rng.below_u32(8)))
                    .collect();
                let _ = main.set_root_hierarchy_node_ids(root_ids);
            }

            7 => {
                let _ = main.retain_layer_filled(wild_object_id, wild_palette_id, wild_material_id);
            }

            8 => {
                let layers = main
                    .object(wild_object_id)
                    .map_or(0, VoxObject::layer_count);

                let sample_ids: Vec<_> =
                    (0..layers).map(|_| material_id(rng.below_u32(4))).collect();

                let _ = main.retain_voxel(wild_object_id, voxel_id(rng.below_u32(6)), &sample_ids);
            }

            9 => {
                let _ = main.release_voxel(wild_object_id, voxel_id(rng.below_u32(6)));
            }

            10 => {
                let _ = main.release_layer(wild_object_id, U32Id::from_u32(rng.below_u32(3)));
            }

            11 => {
                let _ = main.move_layer(
                    wild_object_id,
                    U32Id::from_u32(rng.below_u32(3)),
                    rng.below(3),
                );
            }

            12 => {
                let _ = main.retain_property_filled(
                    wild_palette_id,
                    format!("p{}", rng.below(4)),
                    wild_value_pool_id,
                    wild_value_id,
                );
            }

            13 => {
                let arity = main
                    .palette(wild_palette_id)
                    .map_or(0, VoxPalette::property_count);

                let row = (0..arity).map(|_| value_id(rng.below_u32(4))).collect();
                let _ = main.retain_material(wild_palette_id, row);
            }

            14 => {
                let _ = main.release_property(wild_palette_id, U32Id::from_u32(rng.below_u32(3)));
            }

            15 => {
                let _ = main.release_object(wild_object_id);
            }

            16 => {
                let _ = main.release_palette(wild_palette_id);
            }

            17 => {
                let _ = main.release_hierarchy_node(wild_node_id);
            }

            18 => {
                let _ = main.release_material(wild_palette_id, wild_material_id);
            }

            19 => {
                let _ = main.release_value_pool_value(wild_value_pool_id, wild_value_id);
            }

            20 => {
                let _ = main.release_value_pool(wild_value_pool_id);
            }

            21 => {
                let _ = main.repaint_materials(
                    wild_palette_id,
                    &HashMap::from([(wild_material_id, material_id(rng.below_u32(4)))]),
                );
            }

            22 => {
                let _ = main.repoint_value_pool_value(
                    wild_value_pool_id,
                    wild_value_id,
                    value_id(rng.below_u32(4)),
                );
            }

            23 => {
                let _ = main.retain_int_value(wild_value_pool_id, rng.below(4) as i64);
            }

            24 => {
                let _ = main.set_material_value(
                    wild_palette_id,
                    wild_material_id,
                    U32Id::from_u32(rng.below_u32(3)),
                    wild_value_id,
                );
            }

            _ => {
                let _ = main.move_object(wild_object_id, rng.below(4));
            }
        }
    }

    // Miri interprets the long operation sequence far too slowly; the unsafe
    // paths it exercises are covered by the focused tests above.
    /// The payoff property: whatever mix of successes and rejections a sequence
    /// of safe-API calls produces, the main always audits clean.
    #[test]
    #[cfg_attr(miri, ignore)]
    fn a_seeded_operation_sequence_keeps_the_state_valid() {
        for seed in 0..3 {
            let mut rng = Lcg(seed);
            let mut main = VoxMain::default();
            for step in 0..600 {
                apply_random_operation(&mut main, &mut rng);

                if step % 60 == 0 {
                    assert_eq!(main.validate(), Ok(()), "seed {seed} step {step}");
                }
            }

            assert_eq!(main.validate(), Ok(()), "seed {seed} before gc");
            main.gc().unwrap();
            assert_eq!(main.validate(), Ok(()), "seed {seed} after gc");
        }
    }

    /// A main with plain node 0, flipbook node 1 over objects 0 and 1, and
    /// palette 0 whose material 0 draws property 0 from a float value pool,
    /// property 1 from a bool one, and property 2 from an int one.
    fn animatable_main() -> VoxMain {
        let mut main: VoxMain = VoxMain::default();
        let a_id = main.retain_object(unit_object("a")).unwrap();
        let b_id = main.retain_object(unit_object("b")).unwrap();
        main.retain_hierarchy_node(VoxHierarchyNode::default())
            .unwrap();

        main.retain_hierarchy_node(flipbook(0, vec![a_id, b_id]))
            .unwrap();

        let floats_id = main.retain_value_pool(VoxValuePool::float(vec![1.0]).unwrap());
        let bools_id = main.retain_value_pool(VoxValuePool::boolean(vec![true]));
        let ints_id = int_value_pool_id(&mut main, vec![0]);

        let mut palette = VoxPalette::default();
        palette
            .retain_property("strength".to_owned(), floats_id)
            .unwrap();

        palette.retain_property("lit".to_owned(), bools_id).unwrap();

        palette.retain_property("face".to_owned(), ints_id).unwrap();

        palette
            .retain_material(vec![value_id(0), value_id(0), value_id(0)])
            .unwrap();

        main.retain_palette(palette).unwrap();
        main
    }

    fn rigid_track(
        node_index: u32,
        interpolation: VoxInterpolation,
        times: Vec<f64>,
        values: VoxRigidTrackValues,
    ) -> VoxRigidTrack {
        VoxRigidTrack {
            node_id: node_id(node_index),
            interpolation,
            times,
            values,
        }
    }

    /// A track on flipbook node 1.
    fn flipbook_track(times: Vec<f64>, frames: Vec<usize>) -> VoxFlipbookTrack {
        VoxFlipbookTrack {
            node_id: node_id(1),
            times,
            frames,
        }
    }

    /// A track on material 0 of palette 0.
    fn palette_track(
        property_index: u32,
        interpolation: VoxInterpolation,
        times: Vec<f64>,
        values: VoxPaletteTrackValues,
    ) -> VoxPaletteTrack {
        VoxPaletteTrack {
            palette_id: palette_id(0),
            material_id: material_id(0),
            property_id: property_id(property_index),
            interpolation,
            times,
            values,
        }
    }

    fn rigid_clip(tracks: Vec<VoxRigidTrack>) -> VoxClip {
        VoxClip {
            rigid_tracks: tracks,
            ..VoxClip::default()
        }
    }

    fn palette_clip(tracks: Vec<VoxPaletteTrack>) -> VoxClip {
        VoxClip {
            palette_tracks: tracks,
            ..VoxClip::default()
        }
    }

    fn scales(values: &[[f64; 3]]) -> VoxRigidTrackValues {
        VoxRigidTrackValues::Scale(
            values
                .iter()
                .map(|&value| TyVector3F64::from(value))
                .collect(),
        )
    }

    /// A clip driving node 0, flipbook node 1, and property 0 of palette 0's
    /// material 0.
    fn driving_clip() -> VoxClip {
        VoxClip {
            name: "drive".to_owned(),
            rigid_tracks: vec![rigid_track(
                0,
                VoxInterpolation::Step,
                vec![0.0],
                scales(&[[1.0, 1.0, 1.0]]),
            )],
            flipbook_tracks: vec![flipbook_track(vec![0.0], vec![1])],
            palette_tracks: vec![palette_track(
                0,
                VoxInterpolation::Step,
                vec![0.0],
                VoxPaletteTrackValues::Float(vec![2.0]),
            )],
        }
    }

    #[test]
    fn retain_clip_takes_each_kind_of_track() {
        let mut main = animatable_main();
        let clip = VoxClip {
            name: "wave".to_owned(),
            rigid_tracks: vec![rigid_track(
                0,
                VoxInterpolation::Linear,
                vec![0.0, 0.5],
                VoxRigidTrackValues::Rotation(vec![
                    TyQuaternionF64::IDENTITY,
                    TyQuaternionF64::from_rotation_z(1.0),
                ]),
            )],
            flipbook_tracks: vec![flipbook_track(vec![0.0, 1.0], vec![0, 1])],
            palette_tracks: vec![
                palette_track(
                    0,
                    VoxInterpolation::Linear,
                    vec![0.0, 1.0],
                    VoxPaletteTrackValues::Float(vec![1.0, 4.0]),
                ),
                palette_track(
                    1,
                    VoxInterpolation::Step,
                    vec![0.0],
                    VoxPaletteTrackValues::Bool(vec![false]),
                ),
                palette_track(
                    2,
                    VoxInterpolation::Linear,
                    vec![0.0, 1.0],
                    VoxPaletteTrackValues::Int(vec![0, 3]),
                ),
            ],
        };

        let clip_id = main.retain_clip(clip.clone()).unwrap();

        assert_eq!(main.clip(clip_id), Some(&clip));
        assert_eq!(main.clip_count(), 1);
        assert_eq!(main.validate(), Ok(()));
    }

    #[test]
    fn retain_clip_rejects_a_target_it_cannot_drive() {
        let mut main = animatable_main();
        let one_key = || VoxPaletteTrackValues::Float(vec![1.0]);

        assert_eq!(
            main.retain_clip(rigid_clip(vec![rigid_track(
                9,
                VoxInterpolation::Step,
                vec![0.0],
                scales(&[[1.0, 1.0, 1.0]]),
            )])),
            Err(Error::TrackNode {
                track: VoxTrackIndex::Rigid(0),
                node_id: node_id(9),
            })
        );

        let mut on_plain_node = flipbook_track(vec![0.0], vec![0]);
        on_plain_node.node_id = node_id(0);
        assert_eq!(
            main.retain_clip(VoxClip {
                flipbook_tracks: vec![on_plain_node],
                ..VoxClip::default()
            }),
            Err(Error::FlipbookTrackNode {
                track: VoxTrackIndex::Flipbook(0),
                node_id: node_id(0),
            })
        );

        let mut on_unknown_palette = palette_track(0, VoxInterpolation::Step, vec![0.0], one_key());
        on_unknown_palette.palette_id = palette_id(9);
        assert_eq!(
            main.retain_clip(palette_clip(vec![on_unknown_palette])),
            Err(Error::TrackPalette {
                track: VoxTrackIndex::Palette(0),
                palette_id: palette_id(9),
            })
        );

        let mut on_unknown_material =
            palette_track(0, VoxInterpolation::Step, vec![0.0], one_key());
        on_unknown_material.material_id = material_id(9);
        assert_eq!(
            main.retain_clip(palette_clip(vec![on_unknown_material])),
            Err(Error::TrackMaterial {
                track: VoxTrackIndex::Palette(0),
                material_id: material_id(9),
            })
        );

        assert_eq!(
            main.retain_clip(palette_clip(vec![palette_track(
                9,
                VoxInterpolation::Step,
                vec![0.0],
                one_key(),
            )])),
            Err(Error::TrackProperty {
                track: VoxTrackIndex::Palette(0),
                property_id: property_id(9),
            })
        );

        assert_eq!(main.clip_count(), 0);
    }

    #[test]
    fn retain_clip_rejects_keys_out_of_time_order() {
        let mut main = animatable_main();
        let mut retain_times = |times: Vec<f64>| {
            let values = vec![[1.0, 1.0, 1.0]; times.len()];
            main.retain_clip(rigid_clip(vec![rigid_track(
                0,
                VoxInterpolation::Step,
                times,
                scales(&values),
            )]))
        };

        let track = VoxTrackIndex::Rigid(0);
        assert_eq!(retain_times(vec![]), Err(Error::EmptyTrack { track }));
        assert_eq!(
            retain_times(vec![-1.0]),
            Err(Error::TrackTime { track, key: 0 })
        );

        assert_eq!(
            retain_times(vec![0.0, 1.0, 1.0]),
            Err(Error::TrackTime { track, key: 2 })
        );

        assert_eq!(
            retain_times(vec![0.0, f64::NAN]),
            Err(Error::TrackTime { track, key: 1 })
        );
    }

    #[test]
    fn retain_clip_takes_three_values_per_cubic_spline_key() {
        let mut main = animatable_main();
        let cubic = |values: &[[f64; 3]]| {
            rigid_clip(vec![rigid_track(
                0,
                VoxInterpolation::CubicSpline,
                vec![0.0, 1.0],
                VoxRigidTrackValues::Position(
                    values
                        .iter()
                        .map(|&value| TyVector3F64::from(value))
                        .collect(),
                ),
            )])
        };

        assert_eq!(
            main.retain_clip(cubic(&[[0.0; 3], [1.0; 3]])),
            Err(Error::TrackValueCount {
                track: VoxTrackIndex::Rigid(0),
                values: 2,
                expected: 6,
            })
        );

        assert!(main.retain_clip(cubic(&[[0.0; 3]; 6])).is_ok());

        assert_eq!(
            main.retain_clip(VoxClip {
                flipbook_tracks: vec![flipbook_track(vec![0.0, 1.0], vec![0])],
                ..VoxClip::default()
            }),
            Err(Error::TrackValueCount {
                track: VoxTrackIndex::Flipbook(0),
                values: 1,
                expected: 2,
            })
        );
    }

    #[test]
    fn retain_clip_holds_rigid_keys_to_the_node_transform_rules() {
        let mut main = animatable_main();
        let track = VoxTrackIndex::Rigid(0);

        assert_eq!(
            main.retain_clip(rigid_clip(vec![rigid_track(
                0,
                VoxInterpolation::Linear,
                vec![0.0, 1.0],
                scales(&[[1.0, 1.0, 1.0], [1.0, 0.0, 1.0]]),
            )])),
            Err(Error::TrackValue { track, value: 1 })
        );

        assert_eq!(
            main.retain_clip(rigid_clip(vec![rigid_track(
                0,
                VoxInterpolation::Step,
                vec![0.0],
                VoxRigidTrackValues::Rotation(vec![
                    TyQuaternionF64::from_xyzw(0.0, 0.0, 0.0, 2.0,)
                ]),
            )])),
            Err(Error::TrackValue { track, value: 0 })
        );

        assert_eq!(
            main.retain_clip(rigid_clip(vec![rigid_track(
                0,
                VoxInterpolation::Step,
                vec![0.0],
                VoxRigidTrackValues::Position(vec![TyVector3F64::new(f64::INFINITY, 0.0, 0.0)]),
            )])),
            Err(Error::TrackValue { track, value: 0 })
        );

        // A cubic spline's tangents may be zero. Only its key values are scales.
        assert!(
            main.retain_clip(rigid_clip(vec![rigid_track(
                0,
                VoxInterpolation::CubicSpline,
                vec![0.0],
                scales(&[[0.0; 3], [1.0; 3], [0.0; 3]]),
            )]))
            .is_ok()
        );
    }

    #[test]
    fn retain_clip_rejects_a_frame_past_the_flipbook() {
        let mut main = animatable_main();

        assert_eq!(
            main.retain_clip(VoxClip {
                flipbook_tracks: vec![flipbook_track(vec![0.0, 1.0], vec![0, 2])],
                ..VoxClip::default()
            }),
            Err(Error::TrackFrame {
                track: VoxTrackIndex::Flipbook(0),
                key: 1,
                frame: 2,
                frame_count: 2,
            })
        );
    }

    #[test]
    fn retain_clip_checks_palette_values_against_the_property() {
        let mut main = animatable_main();
        let track = VoxTrackIndex::Palette(0);
        let mut retain = |property_index, interpolation, values| {
            let times = vec![0.0, 1.0];
            main.retain_clip(palette_clip(vec![palette_track(
                property_index,
                interpolation,
                times,
                values,
            )]))
        };

        assert_eq!(
            retain(
                1,
                VoxInterpolation::Step,
                VoxPaletteTrackValues::Float(vec![0.0, 1.0])
            ),
            Err(Error::TrackValueKind { track })
        );

        assert_eq!(
            retain(
                1,
                VoxInterpolation::Linear,
                VoxPaletteTrackValues::Bool(vec![true, false])
            ),
            Err(Error::TrackInterpolation { track })
        );

        assert_eq!(
            retain(
                0,
                VoxInterpolation::Linear,
                VoxPaletteTrackValues::Float(vec![1.0, f64::INFINITY])
            ),
            Err(Error::TrackValue { track, value: 1 })
        );

        assert_eq!(
            retain(
                0,
                VoxInterpolation::Step,
                VoxPaletteTrackValues::Float(vec![f64::NAN, 1.0])
            ),
            Err(Error::TrackValue { track, value: 0 })
        );

        // A held infinity is a float value. Only a blend needs finite ones.
        assert!(
            retain(
                0,
                VoxInterpolation::Step,
                VoxPaletteTrackValues::Float(vec![1.0, f64::INFINITY])
            )
            .is_ok()
        );
    }

    #[test]
    fn retain_clip_rejects_a_repeated_target() {
        let mut main = animatable_main();
        let turn = || {
            rigid_track(
                0,
                VoxInterpolation::Step,
                vec![0.0],
                VoxRigidTrackValues::Rotation(vec![TyQuaternionF64::IDENTITY]),
            )
        };

        assert_eq!(
            main.retain_clip(rigid_clip(vec![turn(), turn()])),
            Err(Error::DuplicateTrackTarget {
                track: VoxTrackIndex::Rigid(1),
            })
        );

        // Another part of the same node's transform is another target.
        let grow = rigid_track(0, VoxInterpolation::Step, vec![0.0], scales(&[[2.0; 3]]));
        assert!(main.retain_clip(rigid_clip(vec![turn(), grow])).is_ok());
    }

    #[test]
    fn releases_wait_for_the_clips_that_drive_them() {
        let mut main = animatable_main();
        let clip_id = main.retain_clip(driving_clip()).unwrap();

        assert_eq!(
            main.release_hierarchy_node(node_id(0)),
            Err(Error::HierarchyNodeAnimated {
                node_id: node_id(0),
                clip_ids: vec![clip_id],
            })
        );

        assert_eq!(
            main.release_hierarchy_node(node_id(1)),
            Err(Error::HierarchyNodeAnimated {
                node_id: node_id(1),
                clip_ids: vec![clip_id],
            })
        );

        assert_eq!(
            main.release_property(palette_id(0), property_id(0)),
            Err(Error::PropertyAnimated {
                property_id: property_id(0),
                clip_ids: vec![clip_id],
            })
        );

        assert_eq!(
            main.release_material(palette_id(0), material_id(0)),
            Err(Error::MaterialAnimated {
                material_id: material_id(0),
                clip_ids: vec![clip_id],
            })
        );

        assert_eq!(
            main.release_palette(palette_id(0)),
            Err(Error::PaletteAnimated {
                palette_id: palette_id(0),
                clip_ids: vec![clip_id],
            })
        );

        main.release_clip(clip_id).unwrap();

        main.release_hierarchy_node(node_id(0)).unwrap();
        main.release_hierarchy_node(node_id(1)).unwrap();
        main.release_property(palette_id(0), property_id(0))
            .unwrap();

        main.release_material(palette_id(0), material_id(0))
            .unwrap();

        main.release_palette(palette_id(0)).unwrap();
        assert_eq!(main.validate(), Ok(()));
    }

    #[test]
    fn releasing_a_track_moves_the_later_tracks_down() {
        let mut main = animatable_main();

        let mut clip = driving_clip();

        clip.rigid_tracks.push(rigid_track(
            0,
            VoxInterpolation::Step,
            vec![0.0],
            positions(&[[1.0, 2.0, 3.0]]),
        ));

        let clip_id = main.retain_clip(clip).unwrap();

        let before = main.clip(clip_id).unwrap().clone();

        main.release_clip_track(clip_id, VoxTrackIndex::Rigid(0))
            .unwrap();

        let after = main.clip(clip_id).unwrap();

        assert_eq!(after.rigid_tracks, before.rigid_tracks[1..]);
        assert_eq!(after.flipbook_tracks, before.flipbook_tracks);
        assert_eq!(after.palette_tracks, before.palette_tracks);
    }

    #[test]
    fn releasing_a_missing_track_errors() {
        let mut main = animatable_main();

        let clip_id = main.retain_clip(driving_clip()).unwrap();

        let before = main.clip(clip_id).unwrap().clone();

        let track = VoxTrackIndex::Flipbook(before.flipbook_tracks.len());

        assert_eq!(
            main.release_clip_track(clip_id, track),
            Err(Error::UnknownTrack { clip_id, track })
        );
        assert_eq!(main.clip(clip_id), Some(&before));

        let stray_id = U32Id::from_u32(9);

        assert_eq!(
            main.release_clip_track(stray_id, VoxTrackIndex::Rigid(0)),
            Err(Error::UnknownClip { clip_id: stray_id })
        );
    }

    #[test]
    fn release_clip_rejects_an_unknown_id() {
        let mut main = animatable_main();

        assert_eq!(
            main.release_clip(U32Id::from_u32(0)),
            Err(Error::UnknownClip {
                clip_id: U32Id::from_u32(0),
            })
        );
    }

    #[test]
    fn gc_renumbers_clips_and_their_targets() {
        let mut main = animatable_main();

        // Each target sits after an entity released before gc, so gc moves it
        // down.
        let gone_node_id = main
            .retain_hierarchy_node(VoxHierarchyNode::default())
            .unwrap();

        let gone_palette_id = main.retain_palette(bare_palette()).unwrap();
        let floats_id = main.retain_value_pool(VoxValuePool::float(vec![1.0, 2.0]).unwrap());
        let mut palette = VoxPalette::default();
        let gone_property_id = palette
            .retain_property("gone".to_owned(), floats_id)
            .unwrap();

        let kept_property_id = palette
            .retain_property("kept".to_owned(), floats_id)
            .unwrap();

        let gone_material_id = palette
            .retain_material(vec![value_id(0), value_id(0)])
            .unwrap();

        let kept_material_id = palette
            .retain_material(vec![value_id(1), value_id(1)])
            .unwrap();

        let kept_palette_id = main.retain_palette(palette).unwrap();
        let gone_clip_id = main.retain_clip(VoxClip::default()).unwrap();

        let kept_node_id = main
            .retain_hierarchy_node(VoxHierarchyNode::default())
            .unwrap();

        let clip = VoxClip {
            rigid_tracks: vec![rigid_track(
                kept_node_id.to_u32(),
                VoxInterpolation::Step,
                vec![0.0],
                scales(&[[1.0; 3]]),
            )],
            palette_tracks: vec![VoxPaletteTrack {
                palette_id: kept_palette_id,
                material_id: kept_material_id,
                property_id: kept_property_id,
                interpolation: VoxInterpolation::Step,
                times: vec![0.0],
                values: VoxPaletteTrackValues::Float(vec![3.0]),
            }],
            ..VoxClip::default()
        };

        let clip_id = main.retain_clip(clip).unwrap();

        main.release_clip(gone_clip_id).unwrap();
        main.release_hierarchy_node(gone_node_id).unwrap();
        main.release_palette(gone_palette_id).unwrap();
        main.release_property(kept_palette_id, gone_property_id)
            .unwrap();

        main.release_material(kept_palette_id, gone_material_id)
            .unwrap();

        let remap = main.gc().unwrap();

        let clip = main.clip(remap.clips.new_id(clip_id).unwrap()).unwrap();

        assert_eq!(clip.rigid_tracks[0].node_id, node_id(2));
        assert_eq!(clip.palette_tracks[0].palette_id, palette_id(1));
        assert_eq!(clip.palette_tracks[0].material_id, material_id(0));
        assert_eq!(clip.palette_tracks[0].property_id, property_id(0));
        assert_eq!(remap.clips.new_id(clip_id), Some(U32Id::from_u32(0)));
        assert_eq!(main.validate(), Ok(()));
    }

    #[test]
    fn clip_ids_by_name_finds_clips_by_label() {
        let mut main = animatable_main();
        let named = |name: &str| VoxClip {
            name: name.to_owned(),
            ..VoxClip::default()
        };

        let walk_id = main.retain_clip(named("walk")).unwrap();
        let run_id = main.retain_clip(named("run")).unwrap();

        assert_eq!(
            main.clip_ids_by_name(),
            Ok(HashMap::from([("walk", walk_id), ("run", run_id)]))
        );

        main.retain_clip(named("walk")).unwrap();
        assert_eq!(
            main.clip_ids_by_name(),
            Err(Error::DuplicateClipName {
                name: "walk".to_owned(),
            })
        );
    }

    fn positions(values: &[[f64; 3]]) -> VoxRigidTrackValues {
        VoxRigidTrackValues::Position(
            values
                .iter()
                .map(|&value| TyVector3F64::from(value))
                .collect(),
        )
    }

    /// `main` with `clip` retained, and the clip's id.
    fn with_clip(mut main: VoxMain, clip: VoxClip) -> (VoxMain, U32Id<BVoxClip>) {
        let clip_id = main.retain_clip(clip).unwrap();

        (main, clip_id)
    }

    /// The value palette track 0 of `clip` gives at each of `times`.
    fn palette_values(clip: VoxClip, times: &[f64]) -> Vec<VoxPropertyValue> {
        let (main, clip_id) = with_clip(animatable_main(), clip);

        times
            .iter()
            .map(|&time| {
                let pose = main.sample_clip(clip_id, time).unwrap();

                pose.material_values[0].value.clone()
            })
            .collect()
    }

    #[test]
    fn a_linear_scale_flip_rejects() {
        let mut main = animatable_main();

        let clip = rigid_clip(vec![rigid_track(
            0,
            VoxInterpolation::Linear,
            vec![0.0, 1.0],
            scales(&[[1.0, 1.0, 1.0], [-1.0, 1.0, 1.0]]),
        )]);

        assert_eq!(
            main.retain_clip(clip),
            Err(Error::TrackCurveZeroScale {
                track: VoxTrackIndex::Rigid(0),
                key: 0,
            })
        );
    }

    #[test]
    fn a_stepped_scale_flip_retains() {
        let mut main = animatable_main();

        let clip = rigid_clip(vec![rigid_track(
            0,
            VoxInterpolation::Step,
            vec![0.0, 1.0],
            scales(&[[1.0, 1.0, 1.0], [-1.0, 1.0, 1.0]]),
        )]);

        main.retain_clip(clip).unwrap();
    }

    #[test]
    fn a_cubic_scale_dipping_through_zero_rejects() {
        let mut main = animatable_main();

        // Both keys are 1, but the tangents pull x down to -0.5 between them.
        let clip = rigid_clip(vec![rigid_track(
            0,
            VoxInterpolation::CubicSpline,
            vec![0.0, 1.0],
            scales(&[
                [0.0, 0.0, 0.0],
                [1.0, 1.0, 1.0],
                [-6.0, 0.0, 0.0],
                [6.0, 0.0, 0.0],
                [1.0, 1.0, 1.0],
                [0.0, 0.0, 0.0],
            ]),
        )]);

        assert_eq!(
            main.retain_clip(clip),
            Err(Error::TrackCurveZeroScale {
                track: VoxTrackIndex::Rigid(0),
                key: 0,
            })
        );
    }

    #[test]
    fn a_cubic_int_leaving_the_int_range_rejects() {
        let mut main = animatable_main();

        let max = (1_i64 << 53) - 1;

        // The curve between the two maximal keys rises to 1.25 times the max.
        let clip = palette_clip(vec![palette_track(
            2,
            VoxInterpolation::CubicSpline,
            vec![0.0, 1.0],
            VoxPaletteTrackValues::Int(vec![0, max, max, -max, max, 0]),
        )]);

        assert_eq!(
            main.retain_clip(clip),
            Err(Error::TrackCurveIntRange {
                track: VoxTrackIndex::Palette(0),
                key: 0,
            })
        );
    }

    #[test]
    fn a_cubic_float_that_can_overflow_rejects() {
        let mut main = animatable_main();

        // A two-second stretch doubles the tangent past the largest float.
        let clip = palette_clip(vec![palette_track(
            0,
            VoxInterpolation::CubicSpline,
            vec![0.0, 2.0],
            VoxPaletteTrackValues::Float(vec![0.0, 0.0, f64::MAX, 0.0, 0.0, 0.0]),
        )]);

        assert_eq!(
            main.retain_clip(clip),
            Err(Error::TrackCurveOverflow {
                track: VoxTrackIndex::Palette(0),
                key: 0,
            })
        );
    }

    #[test]
    fn a_track_holds_its_nearest_key_outside_its_keys() {
        let clip = rigid_clip(vec![rigid_track(
            0,
            VoxInterpolation::Linear,
            vec![1.0, 2.0],
            positions(&[[0.0, 0.0, 0.0], [10.0, 0.0, 0.0]]),
        )]);

        let (main, clip_id) = with_clip(animatable_main(), clip);

        let x = |time| {
            let pose = main.sample_clip(clip_id, time).unwrap();

            let VoxTransformField::Position(position) = pose.node_fields[0].field else {
                panic!("a position track gives a position");
            };

            position.x
        };

        assert_eq!([x(0.0), x(1.5), x(2.0), x(9.0)], [0.0, 5.0, 10.0, 10.0]);
    }

    #[test]
    fn a_linear_rotation_blends_along_the_shortest_arc() {
        let quarter_turn = TyQuaternionF64::from_rotation_z(FRAC_PI_2);

        let eighth_turn = TyQuaternionF64::from_rotation_z(FRAC_PI_2 / 2.0);

        // The second key's negation is the same turn the long way round.
        for end in [quarter_turn, -quarter_turn] {
            let clip = rigid_clip(vec![rigid_track(
                0,
                VoxInterpolation::Linear,
                vec![0.0, 1.0],
                VoxRigidTrackValues::Rotation(vec![TyQuaternionF64::IDENTITY, end]),
            )]);

            let (main, clip_id) = with_clip(animatable_main(), clip);

            let pose = main.sample_clip(clip_id, 0.5).unwrap();

            let VoxTransformField::Rotation(rotation) = pose.node_fields[0].field else {
                panic!("a rotation track gives a rotation");
            };

            assert!(rotation.abs_diff_eq(eighth_turn, 1e-12), "{rotation}");
        }
    }

    #[test]
    fn a_cubic_rotation_with_no_direction_errors_at_that_time() {
        // From w = 1 to w = -1 with flat tangents, every component is zero
        // halfway.
        let flat = TyQuaternionF64::from_xyzw(0.0, 0.0, 0.0, 0.0);

        let clip = rigid_clip(vec![rigid_track(
            0,
            VoxInterpolation::CubicSpline,
            vec![0.0, 1.0],
            VoxRigidTrackValues::Rotation(vec![
                flat,
                TyQuaternionF64::IDENTITY,
                flat,
                flat,
                -TyQuaternionF64::IDENTITY,
                flat,
            ]),
        )]);

        let (main, clip_id) = with_clip(animatable_main(), clip);

        assert_eq!(
            main.sample_clip(clip_id, 0.5),
            Err(Error::TrackSample {
                clip_id,
                track: VoxTrackIndex::Rigid(0),
            })
        );

        let pose = main.sample_clip(clip_id, 0.25).unwrap();

        let VoxTransformField::Rotation(rotation) = pose.node_fields[0].field else {
            panic!("a rotation track gives a rotation");
        };

        assert!(
            rotation.abs_diff_eq(TyQuaternionF64::IDENTITY, 1e-12),
            "{rotation}"
        );
    }

    #[test]
    fn a_cubic_float_follows_its_tangents() {
        let clip = palette_clip(vec![palette_track(
            0,
            VoxInterpolation::CubicSpline,
            vec![0.0, 1.0],
            VoxPaletteTrackValues::Float(vec![0.0, 1.0, -6.0, 6.0, 1.0, 0.0]),
        )]);

        assert_eq!(
            palette_values(clip, &[0.0, 0.5, 1.0]),
            [
                VoxPropertyValue::Float(1.0),
                VoxPropertyValue::Float(-0.5),
                VoxPropertyValue::Float(1.0),
            ]
        );
    }

    #[test]
    fn a_blended_int_rounds_halves_away_from_zero() {
        for (end, expected) in [(5, [0, 2, 3]), (-5, [0, -2, -3])] {
            let clip = palette_clip(vec![palette_track(
                2,
                VoxInterpolation::Linear,
                vec![0.0, 1.0],
                VoxPaletteTrackValues::Int(vec![0, end]),
            )]);

            assert_eq!(
                palette_values(clip, &[0.0, 0.3, 0.5]),
                expected.map(VoxPropertyValue::Int)
            );
        }
    }

    #[test]
    fn a_stepped_float_keeps_its_infinity() {
        let clip = palette_clip(vec![palette_track(
            0,
            VoxInterpolation::Step,
            vec![0.0, 1.0],
            VoxPaletteTrackValues::Float(vec![1.0, f64::INFINITY]),
        )]);

        assert_eq!(
            palette_values(clip, &[0.5, 1.5]),
            [
                VoxPropertyValue::Float(1.0),
                VoxPropertyValue::Float(f64::INFINITY),
            ]
        );
    }

    #[test]
    fn flipbook_and_bool_tracks_step() {
        let clip = VoxClip {
            flipbook_tracks: vec![flipbook_track(vec![0.0, 1.0], vec![0, 1])],
            palette_tracks: vec![palette_track(
                1,
                VoxInterpolation::Step,
                vec![0.0, 1.0],
                VoxPaletteTrackValues::Bool(vec![true, false]),
            )],
            ..VoxClip::default()
        };

        let (main, clip_id) = with_clip(animatable_main(), clip);

        let frame_and_lit = |time| {
            let pose = main.sample_clip(clip_id, time).unwrap();

            (
                pose.flipbook_frames[0],
                pose.material_values[0].value.clone(),
            )
        };

        let frame = |frame| VoxFlipbookFrame {
            node_id: node_id(1),
            frame,
        };

        assert_eq!(
            frame_and_lit(0.99),
            (frame(0), VoxPropertyValue::Bool(true))
        );
        assert_eq!(
            frame_and_lit(1.0),
            (frame(1), VoxPropertyValue::Bool(false))
        );
    }

    #[test]
    fn a_negative_or_non_finite_time_errors() {
        let (main, clip_id) = with_clip(animatable_main(), driving_clip());

        for time in [-0.1, f64::NAN, f64::INFINITY] {
            assert_eq!(main.sample_clip(clip_id, time), Err(Error::ClipTime));
        }
    }

    #[test]
    fn an_unknown_clip_errors() {
        let main = animatable_main();

        let clip_id = U32Id::from_u32(0);

        assert_eq!(
            main.sample_clip(clip_id, 0.0),
            Err(Error::UnknownClip { clip_id })
        );
    }

    #[test]
    fn a_pose_writes_driven_fields_over_the_rest_transform() {
        let quarter_turn = TyQuaternionF64::from_rotation_z(FRAC_PI_2);

        let clip = rigid_clip(vec![
            rigid_track(
                0,
                VoxInterpolation::Step,
                vec![0.0],
                VoxRigidTrackValues::Rotation(vec![quarter_turn]),
            ),
            rigid_track(
                0,
                VoxInterpolation::Step,
                vec![0.0],
                positions(&[[1.0, 2.0, 3.0]]),
            ),
        ]);

        let (main, clip_id) = with_clip(animatable_main(), clip);

        let pose = main.sample_clip(clip_id, 0.0).unwrap();

        assert_eq!(
            pose.node_fields,
            [
                VoxNodeField {
                    node_id: node_id(0),
                    field: VoxTransformField::Rotation(quarter_turn),
                },
                VoxNodeField {
                    node_id: node_id(0),
                    field: VoxTransformField::Position(TyVector3F64::new(1.0, 2.0, 3.0)),
                },
            ]
        );

        let rest = TyTransformF64 {
            scale: TyVector3F64::splat(2.0),
            ..TyTransformF64::default()
        };

        assert_eq!(
            pose.node_transform(node_id(0), rest),
            TyTransformF64 {
                position: TyVector3F64::new(1.0, 2.0, 3.0),
                rotation: quarter_turn,
                scale: TyVector3F64::splat(2.0),
            }
        );
        assert_eq!(pose.node_transform(node_id(1), rest), rest);
    }

    #[test]
    fn a_clip_lasts_until_its_latest_key() {
        let clip = VoxClip {
            flipbook_tracks: vec![flipbook_track(vec![0.0, 2.5], vec![0, 1])],
            palette_tracks: vec![palette_track(
                0,
                VoxInterpolation::Linear,
                vec![0.5, 1.0],
                VoxPaletteTrackValues::Float(vec![1.0, 2.0]),
            )],
            ..VoxClip::default()
        };

        assert_eq!(clip.duration(), 2.5);
        assert_eq!(VoxClip::default().duration(), 0.0);
    }
}
