use crate::{
    Error, Result,
    operations::node::{
        NodeListLayout, NodeListOptions, NodeListViews, PatternView, TransformView,
    },
};
use branded_id::U32Id;
use pathspec::GitIgnoreRegex;
use std::{collections::HashMap, f64::consts::PI};
use treegrid::{
    BTreeGridNode, TreeGrid, TreeGridBoxHierarchyOptions, TreeGridLabel,
    TreeGridRenderBoxHierarchy, TreeGridRenderJson, TreeGridValue,
};
use treeselect::TreeSelection;
use ty_math::{TyQuaternionExt, TyTransformF64, TyVector3F64, TyVector3U32};
use voxcore::{BVoxHierarchyNode, BVoxObject, VoxExt, VoxMain, VoxObject};

/// A hierarchy-node id in the loaded [`VoxMain`], aliased so signatures stay
/// short and a node id never mixes with an object id.
type NodeId = U32Id<BVoxHierarchyNode>;

/// An object id in the loaded [`VoxMain`], aliased alongside [`NodeId`] to keep
/// the node-versus-object distinction in the type system.
type ObjectId = U32Id<BVoxObject>;

/// A node id in the [`TreeGrid`] being populated, aliased beside [`NodeId`] and
/// [`ObjectId`] so the three id spaces stay distinct in signatures.
type GridNodeId = U32Id<BTreeGridNode>;

/// Renders the scene graph of `main` under `options`: a `root` section over
/// each root subtree, then an `unplaced` section of the nodes nothing places
/// and the objects no node places, with instanced nodes marked. Errors when a
/// `pattern` is malformed or matches nothing.
pub fn node_list<T: VoxExt>(main: &VoxMain<T>, options: &NodeListOptions) -> Result<String> {
    let scene = Scene::from_main(main);

    let placements = scene.enumerate_placements();

    let marks = match &options.pattern {
        Some(pattern) => Marks::from_pattern(&placements, pattern)?,
        None => Marks::everything(placements.len()),
    };

    let mut walk = Walk {
        scene: &scene,
        collapse_instances: options.collapse_instances,
        views: options.views,
        seen: HashMap::new(),
        grid: TreeGrid::new(),
    };

    walk.populate(&placements, &marks);

    Ok(match options.layout {
        NodeListLayout::BoxHierarchy => {
            // Collapsed ancestors print a flat list whose roots take connectors;
            // the section form prints `root` / `unplaced` as bare headers.
            let hierarchy = TreeGridBoxHierarchyOptions::default().with_bare_roots(marks.sections);
            walk.grid.render_box_hierarchy(&hierarchy)
        }

        NodeListLayout::JsonCompact => walk.grid.render_json_compact(),

        NodeListLayout::JsonPretty => walk.grid.render_json_pretty(),
    })
}

/// A thin view over the loaded [`VoxMain`], which stays the single source of
/// truth for names, children, transforms, and grid boxes. The only derived data
/// is the placement count per node and object, tallied once and read back to
/// drive the instanced and unplaced marks: a node's count is its parent
/// references plus a root listing, an object's its parent references; two or
/// more is instanced, zero unplaced.
struct Scene<'a, T: VoxExt> {
    /// The loaded main, read directly for every per-entity lookup.
    main: &'a VoxMain<T>,

    /// Placement count per placed node and object.
    placement_counts: HashMap<Entity, usize>,
}

impl<'a, T: VoxExt> Scene<'a, T> {
    /// Tallies the placement counts over `main`; every other datum is read back
    /// from `main` on demand.
    fn from_main(main: &'a VoxMain<T>) -> Scene<'a, T> {
        let mut placement_counts = HashMap::new();

        let mut place = |entity| *placement_counts.entry(entity).or_default() += 1;

        for &root_id in main.root_hierarchy_node_ids() {
            place(Entity::Node(root_id));
        }

        for (_, node) in main.iter_hierarchy_nodes() {
            for &child_id in node.child_node_ids() {
                place(Entity::Node(child_id));
            }

            for &object_id in node.placed_object_ids() {
                place(Entity::Object(object_id));
            }
        }

        Scene {
            main,
            placement_counts,
        }
    }

    /// How many times `entity` is placed; `0` when nothing places it.
    fn placement_count(&self, entity: Entity) -> usize {
        self.placement_counts.get(&entity).copied().unwrap_or(0)
    }

    /// Every placement in render order: each root subtree in the `root`
    /// section, then each unplaced-node subtree and the orphan objects no node
    /// places in the `unplaced` section. Each carries its path, the chain of
    /// names from its section root, and the world transform of whatever places
    /// it. A node reached through several parents yields one placement per path.
    fn enumerate_placements(&self) -> Vec<Placement> {
        let mut placements = Vec::new();
        let identity = TyTransformF64::default();

        for &root_id in self.main.root_hierarchy_node_ids() {
            self.enumerate_from(root_id, "root", "", identity, None, &mut placements);
        }

        for (node_id, _) in self.main.iter_hierarchy_nodes() {
            if self.placement_count(Entity::Node(node_id)) == 0 {
                self.enumerate_from(node_id, "unplaced", "", identity, None, &mut placements);
            }
        }

        // An orphan object has just its name as a path and no placing node.
        for (object_id, object) in self.main.iter_objects() {
            if self.placement_count(Entity::Object(object_id)) == 0 {
                placements.push(Placement {
                    path: object.name().to_string(),
                    entity: Entity::Object(object_id),
                    section: "unplaced",
                    parent_world: identity,
                    parent_index: None,
                });
            }
        }

        placements
    }

    /// Records this node placement, then its child-node subtrees, then its
    /// child objects, the order the listing prints them in.
    fn enumerate_from(
        &self,
        node_id: NodeId,
        section: &'static str,
        parent_path: &str,
        parent_world: TyTransformF64,
        parent_index: Option<usize>,
        placements: &mut Vec<Placement>,
    ) {
        let node = self
            .main
            .hierarchy_node(node_id)
            .expect("a placed node is one of the main's");

        let path = child_path(parent_path, &node.name);
        let world = parent_world.compose(&node.transform);
        let index = placements.len();

        placements.push(Placement {
            path: path.clone(),
            entity: Entity::Node(node_id),
            section,
            parent_world,
            parent_index,
        });

        for &child_id in node.child_node_ids() {
            self.enumerate_from(child_id, section, &path, world, Some(index), placements);
        }

        for &object_id in node.placed_object_ids() {
            let object = self
                .main
                .object(object_id)
                .expect("a placed object is one of the main's");

            placements.push(Placement {
                path: child_path(&path, object.name()),
                entity: Entity::Object(object_id),
                section,
                parent_world: world,
                parent_index: Some(index),
            });
        }
    }
}

/// One placement from [`Scene::enumerate_placements`]: a node or an object, its
/// path, and the world transform of whatever places it.
struct Placement {
    /// The chain of names from the section root to this placement.
    path: String,

    /// The node or object placed here.
    entity: Entity,

    /// The header of the section the placement lists under.
    section: &'static str,

    /// The world transform of the placing parent.
    parent_world: TyTransformF64,

    /// The placing parent's index in the enumeration, `None` at a section
    /// root or an orphan object.
    parent_index: Option<usize>,
}

/// A placement's entity: a hierarchy node or a leaf object.
#[derive(Clone, Copy, Eq, Hash, PartialEq)]
enum Entity {
    /// A hierarchy node.
    Node(NodeId),

    /// A leaf object.
    Object(ObjectId),
}

/// Joins `parent` and `name` into a path, dropping an empty parent so a path
/// never leads with a separator.
fn child_path(parent: &str, name: &str) -> String {
    if parent.is_empty() {
        name.to_string()
    } else {
        format!("{parent}/{name}")
    }
}

/// What a `pattern` makes of each placement, by enumeration index, resolved
/// once before the walk.
struct Marks {
    /// Whether the placement shows: it is selected or leads to a selection.
    shown: Vec<bool>,

    /// Whether the placement prints as a grid root, behind an `ancestors`
    /// marker unless it is top-level: a match root, one whose parent is
    /// unselected, under `collapse_ancestors`.
    flat: Vec<bool>,

    /// Whether a `descendants` marker stands in for the placement's shown
    /// children: a match root with any under `collapse_descendants`.
    folded: Vec<bool>,

    /// Whether top-level placements print under their section header, which
    /// `collapse_ancestors` drops along with every placement above a match
    /// root.
    sections: bool,
}

impl Marks {
    /// Every placement shown in its section, the listing without a pattern.
    fn everything(count: usize) -> Marks {
        Marks {
            shown: vec![true; count],
            flat: vec![false; count],
            folded: vec![false; count],
            sections: true,
        }
    }

    /// Resolves `pattern` over `placements`, erroring on a malformed pattern
    /// or when nothing matches.
    fn from_pattern(placements: &[Placement], pattern: &PatternView) -> Result<Marks> {
        let patterns = GitIgnoreRegex::from_spans_ignore_inert(&pattern.globs)?;

        let matched: Vec<bool> = placements
            .iter()
            .map(|placement| {
                let matched = match placement.entity {
                    Entity::Node(_) => {
                        pathspec::is_directory_path_match(&patterns, &placement.path)
                    }

                    Entity::Object(_) => pathspec::is_file_path_match(&patterns, &placement.path),
                };
                matched == Some(true)
            })
            .collect();

        if !matched.contains(&true) {
            return Err(Error::invalid(format!(
                "no node or object matched pattern '{}'",
                pattern.globs.join("' '")
            )));
        }

        let parent_indices: Vec<Option<usize>> = placements
            .iter()
            .map(|placement| placement.parent_index)
            .collect();

        let selection = TreeSelection::from_matches(matched, &parent_indices);

        // An object is a leaf, so it leads to a selection only by being one.
        let shown = selection.visible().to_vec();

        let mut match_root = vec![false; placements.len()];

        for &index in selection.match_roots() {
            match_root[index] = true;
        }

        let mut folded = vec![false; placements.len()];

        if pattern.collapse_descendants {
            for (index, placement) in placements.iter().enumerate() {
                if let Some(parent_index) = placement.parent_index
                    && shown[index]
                    && match_root[parent_index]
                {
                    folded[parent_index] = true;
                }
            }
        }

        let flat = if pattern.collapse_ancestors {
            match_root
        } else {
            vec![false; placements.len()]
        };

        Ok(Marks {
            shown,
            flat,
            folded,
            sections: !pattern.collapse_ancestors,
        })
    }
}

/// One populate pass over a [`Scene`].
struct Walk<'a, T: VoxExt> {
    /// The scene being rendered.
    scene: &'a Scene<'a, T>,

    /// Collapse repeat instances to a stub after the first placement.
    collapse_instances: bool,

    /// The per-node and per-object subtrees to append.
    views: NodeListViews,

    /// Placements of each shared node and object already shown, so each
    /// instance gets its index.
    seen: HashMap<Entity, usize>,

    /// The grid being populated, rendered once the walk completes.
    grid: TreeGrid,
}

impl<T: VoxExt> Walk<'_, T> {
    /// Populates the shown placements into the grid in enumeration order, which
    /// is render order. A placement hangs under its parent's grid node, so one
    /// whose parent printed no children, being hidden, a stub, or folded, is
    /// skipped along with its subtree.
    fn populate(&mut self, placements: &[Placement], marks: &Marks) {
        let mut grid_ids: Vec<Option<GridNodeId>> = vec![None; placements.len()];
        let mut section: Option<(&str, GridNodeId)> = None;

        for (index, placement) in placements.iter().enumerate() {
            if !marks.shown[index] {
                continue;
            }

            let parent_id = if marks.flat[index] {
                // A flat match root keeps its stored parent world transform, so
                // its hidden ancestors' placement holds.
                placement
                    .parent_index
                    .map(|_| self.grid.retain_root(TreeGridLabel::bare("ancestors")))
            } else if let Some(parent_index) = placement.parent_index {
                if grid_ids[parent_index].is_none() {
                    continue;
                }
                grid_ids[parent_index]
            } else if marks.sections {
                let section_id = match section {
                    Some((header, section_id)) if header == placement.section => section_id,

                    _ => self
                        .grid
                        .retain_root(TreeGridLabel::bare(placement.section)),
                };
                section = Some((placement.section, section_id));
                Some(section_id)
            } else {
                // Collapsed ancestors hide every placement above a match root.
                continue;
            };

            match placement.entity {
                Entity::Node(node_id) => {
                    let children_id = self.build_node(node_id, parent_id, placement.parent_world);

                    match children_id {
                        Some(grid_node_id) if marks.folded[index] => {
                            self.grid
                                .retain_child(grid_node_id, TreeGridLabel::bare("descendants"));
                        }

                        _ => grid_ids[index] = children_id,
                    }
                }

                Entity::Object(object_id) => {
                    self.build_object(object_id, parent_id, placement.parent_world)
                }
            }
        }
    }

    /// Retains `entity` under `parent_id`, or as a grid root when there is
    /// none, labeled with its quoted `name` and carrying its tag. Returns the
    /// grid node and the entity's instance index, which counts its placements
    /// already shown and is present only for a shared entity, so a nonzero
    /// index is a repeat.
    fn retain_entity(
        &mut self,
        parent_id: Option<GridNodeId>,
        entity: Entity,
        name: &str,
    ) -> (GridNodeId, Option<usize>) {
        let instance_index = (self.scene.placement_count(entity) >= 2).then(|| {
            let shown = self.seen.entry(entity).or_default();
            *shown += 1;
            *shown - 1
        });

        let mut tag = match entity {
            Entity::Node(id) => format!("node: {id}"),
            Entity::Object(id) => format!("object: {id}"),
        };

        if let Some(instance_index) = instance_index {
            tag.push_str(&format!(", instance: {instance_index}"));
        }

        let label = TreeGridLabel::quoted(name);

        let grid_node_id = match parent_id {
            Some(parent_id) => self.grid.retain_child(parent_id, label),
            None => self.grid.retain_root(label),
        };

        self.grid
            .push_value(grid_node_id, TreeGridValue::new(format!("{{{tag}}}")));

        (grid_node_id, instance_index)
    }

    /// Retains a leaf under `parent_id` carrying one pre-formatted value.
    fn retain_value_leaf(&mut self, parent_id: GridNodeId, label: impl Into<String>, text: String) {
        let leaf_id = self
            .grid
            .retain_child(parent_id, TreeGridLabel::bare(label));
        self.grid.push_value(leaf_id, TreeGridValue::new(text));
    }

    /// Builds node `id` and its `transform` subtree. Returns the grid node its
    /// children hang under, or `None` for a repeat instance that
    /// `collapse_instances` stubs.
    fn build_node(
        &mut self,
        id: NodeId,
        parent_id: Option<GridNodeId>,
        parent_world: TyTransformF64,
    ) -> Option<GridNodeId> {
        let node = self
            .scene
            .main
            .hierarchy_node(id)
            .expect("a placed node is one of the main's");

        let (grid_node_id, instance_index) =
            self.retain_entity(parent_id, Entity::Node(id), &node.name);

        if self.collapse_instances && instance_index.is_some_and(|index| index > 0) {
            return None;
        }

        if let Some(view) = self.views.transforms {
            let transform = if view.world {
                parent_world.compose(&node.transform)
            } else {
                node.transform
            };

            self.build_transform(grid_node_id, view, transform);
        }

        Some(grid_node_id)
    }

    /// Builds the `transform` subtree of `transform` under `view`.
    fn build_transform(
        &mut self,
        parent_id: GridNodeId,
        view: TransformView,
        transform: TyTransformF64,
    ) {
        let subtree_id = self
            .grid
            .retain_child(parent_id, TreeGridLabel::bare("transform"));

        let mut rotation = transform.rotation.to_euler_radians();

        if view.degrees {
            rotation *= 180.0 / PI;
        }

        let precision = view.precision;

        self.retain_value_leaf(
            subtree_id,
            "position",
            format_vec3(transform.position, precision),
        );

        self.retain_value_leaf(subtree_id, "rotation", format_vec3(rotation, precision));

        self.retain_value_leaf(subtree_id, "scale", format_vec3(transform.scale, precision));
    }

    /// Builds object `id`, its enabled rows, then its `layers` subtree.
    /// `placing_world` is the world transform of the placing node.
    fn build_object(
        &mut self,
        id: ObjectId,
        parent_id: Option<GridNodeId>,
        placing_world: TyTransformF64,
    ) {
        let object = self
            .scene
            .main
            .object(id)
            .expect("a placed object is one of the main's");

        let (grid_node_id, _) = self.retain_entity(parent_id, Entity::Object(id), object.name());

        self.build_object_rows(grid_node_id, object, placing_world);

        if self.views.layers {
            self.build_layers(grid_node_id, object);
        }
    }

    /// Builds the enabled rows for `object` under `parent_id`, in display order.
    /// An edit grid with no authoring margin shows its rows as `null`; the
    /// runtime grid is always shown, a zero-size box at the object's origin when
    /// it has no live voxels. `placing_world` folds an origin into world space
    /// when its view asks.
    fn build_object_rows(
        &mut self,
        parent_id: GridNodeId,
        object: &VoxObject,
        placing_world: TyTransformF64,
    ) {
        let origin = object.origin().as_dvec3();
        let build = object.bounds().as_dvec3();
        let edit = edit_present(object);

        // The runtime grid as (node-relative min corner, size). An object with no
        // live voxels has a zero-size grid at its origin.
        let (runtime_min, runtime_size) = match object.live_extent() {
            Some((min, size)) => (origin + min.as_dvec3(), size.as_dvec3()),
            None => (origin, TyVector3F64::ZERO),
        };

        let views = self.views;

        if let Some(view) = views.edit_origins {
            let value = edit.then(|| origin_value(origin, view.world, placing_world));
            self.retain_vector_leaf(parent_id, "edit-origin", value, view.precision);
        }

        if let Some(precision) = views.edit_bounds {
            let corners = edit.then(|| (origin, origin + build));
            self.retain_bounds(parent_id, "edit-bounds", corners, precision);
        }

        if let Some(precision) = views.edit_extents {
            self.retain_vector_leaf(parent_id, "edit-extents", edit.then_some(build), precision);
        }

        if let Some(view) = views.runtime_origins {
            let value = Some(origin_value(runtime_min, view.world, placing_world));
            self.retain_vector_leaf(parent_id, "runtime-origin", value, view.precision);
        }

        if let Some(precision) = views.runtime_bounds {
            let corners = Some((runtime_min, runtime_min + runtime_size));
            self.retain_bounds(parent_id, "runtime-bounds", corners, precision);
        }

        if let Some(precision) = views.runtime_extents {
            self.retain_vector_leaf(parent_id, "runtime-extents", Some(runtime_size), precision);
        }

        if views.voxel_counts {
            self.retain_value_leaf(parent_id, "voxel-count", object.live_count().to_string());
        }
    }

    /// Retains a `label: [x, y, z]` leaf, or `label: null` when `value` is
    /// `None`, the underlying grid being absent.
    fn retain_vector_leaf(
        &mut self,
        parent_id: GridNodeId,
        label: &str,
        value: Option<TyVector3F64>,
        precision: usize,
    ) {
        let text = match value {
            Some(vector) => format_vec3(vector, precision),
            None => "null".to_string(),
        };

        self.retain_value_leaf(parent_id, label, text);
    }

    /// Retains a `label` subtree over a `min` and a `max` corner leaf, or
    /// `label: null` when `corners` is `None`, the underlying grid being absent.
    fn retain_bounds(
        &mut self,
        parent_id: GridNodeId,
        label: &str,
        corners: Option<(TyVector3F64, TyVector3F64)>,
        precision: usize,
    ) {
        let Some((min, max)) = corners else {
            self.retain_value_leaf(parent_id, label, "null".to_string());
            return;
        };

        let subtree_id = self
            .grid
            .retain_child(parent_id, TreeGridLabel::bare(label));

        self.retain_value_leaf(subtree_id, "min", format_vec3(min, precision));

        self.retain_value_leaf(subtree_id, "max", format_vec3(max, precision));
    }

    /// Builds the `layers` subtree, one child per layer, `layers: []` when the
    /// object has none.
    fn build_layers(&mut self, parent_id: GridNodeId, object: &VoxObject) {
        if object.layer_count() == 0 {
            self.retain_value_leaf(parent_id, "layers", "[]".to_string());
            return;
        }

        let subtree_id = self
            .grid
            .retain_child(parent_id, TreeGridLabel::bare("layers"));

        for (_, palette_id) in object.iter_layers() {
            let materials = self
                .scene
                .main
                .palette(palette_id)
                .expect("a layer's palette is one of the main's")
                .material_count();

            self.retain_value_leaf(
                subtree_id,
                palette_id.to_string(),
                format!("{{materials: {materials}}}"),
            );
        }
    }
}

/// Whether `object` has a distinct edit grid: its build volume adds margin around
/// the tight live extent or offsets it from the grid min corner. This mirrors the
/// condition `info` uses to report an object's edit bounds. An empty object counts
/// as having an edit grid when its build volume is non-empty.
fn edit_present(object: &VoxObject) -> bool {
    let build = object.bounds();

    match object.live_extent() {
        Some((min, size)) => min != TyVector3U32::ZERO || size != build,
        None => build != TyVector3U32::ZERO,
    }
}

/// An origin corner in the space its view asks for: the node-local offset itself,
/// or that corner as a point through the placing node's `world` transform.
fn origin_value(corner: TyVector3F64, world: bool, placing_world: TyTransformF64) -> TyVector3F64 {
    if world {
        placing_world.transform_point(corner)
    } else {
        corner
    }
}

/// Formats a vector as `[x, y, z]`, each to `precision` decimal places.
fn format_vec3(vector: TyVector3F64, precision: usize) -> String {
    // Add zero to fold any -0.0 component to 0.0 so a zero never renders as
    // "-0.00" (a euler decomposition can yield a signed zero).
    let vector = vector + TyVector3F64::ZERO;
    format!(
        "[{:.p$}, {:.p$}, {:.p$}]",
        vector.x,
        vector.y,
        vector.z,
        p = precision
    )
}

#[cfg(test)]
mod tests {
    use crate::{
        Result,
        operations::node::{
            NodeListLayout, NodeListOptions, NodeListViews, OriginView, PatternView, TransformView,
            node_list,
        },
    };
    use branded_id::U32Id;
    use ty_math::{TyQuaternionF64, TyTransformF64, TyVector3F64, TyVector3I32, TyVector3U32};
    use voxcore::{
        BVoxHierarchyNode, BVoxObject, BVoxPalette, VoxHierarchyNode, VoxHierarchyNodeKind,
        VoxMain, VoxObject, VoxPalette, VoxValuePool,
    };

    /// Renders `main` with the given patterns and collapse flags, unwrapping.
    fn show(
        main: &VoxMain,
        patterns: &[&str],
        collapse_instances: bool,
        collapse_ancestors: bool,
        collapse_descendants: bool,
    ) -> String {
        try_show(
            main,
            patterns,
            collapse_instances,
            collapse_ancestors,
            collapse_descendants,
        )
        .unwrap()
    }

    /// Renders `main` with the given patterns, returning the error instead of
    /// unwrapping. An empty slice means no filter.
    fn try_show(
        main: &VoxMain,
        patterns: &[&str],
        collapse_instances: bool,
        collapse_ancestors: bool,
        collapse_descendants: bool,
    ) -> Result<String> {
        // The collapse flags live inside the pattern; without one they are moot,
        // which the command enforces with a clap `requires`.
        let pattern = (!patterns.is_empty()).then(|| PatternView {
            globs: patterns.iter().map(|glob| glob.to_string()).collect(),
            collapse_ancestors,
            collapse_descendants,
        });
        node_list(
            main,
            &NodeListOptions {
                pattern,
                collapse_instances,
                ..NodeListOptions::default()
            },
        )
    }

    /// Renders `main` with the given views, no pattern or collapse flags.
    fn render_views(main: &VoxMain, views: NodeListViews) -> String {
        node_list(
            main,
            &NodeListOptions {
                views,
                ..NodeListOptions::default()
            },
        )
        .unwrap()
    }

    /// A 1x1x1 object; only its name matters to the tree.
    fn object(name: &str) -> VoxObject {
        VoxObject::new(name.to_owned(), TyVector3U32::new(1, 1, 1)).unwrap()
    }

    /// An object with build volume `bounds`, grid `origin`, and every voxel in
    /// the inclusive `[lo, hi]` box made live, so its tight runtime extent is that
    /// box. `lo`/`hi` must lie inside `bounds`.
    fn object_live(
        name: &str,
        bounds: (u32, u32, u32),
        origin: (i32, i32, i32),
        lo: (u32, u32, u32),
        hi: (u32, u32, u32),
    ) -> VoxObject {
        let mut object = VoxObject::new(
            name.to_owned(),
            TyVector3U32::new(bounds.0, bounds.1, bounds.2),
        )
        .unwrap();
        object.set_origin(TyVector3I32::new(origin.0, origin.1, origin.2));
        for x in lo.0..=hi.0 {
            for y in lo.1..=hi.1 {
                for z in lo.2..=hi.2 {
                    let voxel_id = object.voxel_id(TyVector3U32::new(x, y, z)).unwrap();
                    object.retain_voxel(voxel_id, &[]).unwrap();
                }
            }
        }
        object
    }

    /// A node carrying `transform`, placing the given child nodes and objects.
    fn node_xf(
        name: &str,
        transform: TyTransformF64,
        child_node_ids: Vec<U32Id<BVoxHierarchyNode>>,
        child_object_ids: Vec<U32Id<BVoxObject>>,
    ) -> VoxHierarchyNode {
        VoxHierarchyNode {
            name: name.to_owned(),
            transform,
            kind: VoxHierarchyNodeKind::Node {
                child_node_ids,
                child_object_ids,
            },
        }
    }

    /// A transform from a position, a `z`-axis rotation in degrees, and a scale.
    fn xf(position: (f64, f64, f64), z_degrees: f64, scale: (f64, f64, f64)) -> TyTransformF64 {
        let rotation = TyQuaternionF64::from_axis_angle(
            TyVector3F64::new(0.0, 0.0, 1.0),
            z_degrees.to_radians(),
        );
        TyTransformF64::new(
            TyVector3F64::new(position.0, position.1, position.2),
            rotation,
            TyVector3F64::new(scale.0, scale.1, scale.2),
        )
    }

    /// A node with the given name, child nodes, and child objects.
    fn node(
        name: &str,
        child_node_ids: Vec<U32Id<BVoxHierarchyNode>>,
        child_object_ids: Vec<U32Id<BVoxObject>>,
    ) -> VoxHierarchyNode {
        node_xf(
            name,
            TyTransformF64::default(),
            child_node_ids,
            child_object_ids,
        )
    }

    /// Retains `object` into `main` under a lone `root` node.
    fn place_under_root(main: &mut VoxMain, object: VoxObject) {
        let object_id = main.retain_object(object).unwrap();
        let root_id = main
            .retain_hierarchy_node(node("root", vec![], vec![object_id]))
            .unwrap();
        main.set_root_hierarchy_node_ids(vec![root_id]).unwrap();
    }

    /// A main of just `object` under a lone `root` node.
    fn root_main(object: VoxObject) -> VoxMain {
        let mut main = VoxMain::default();
        place_under_root(&mut main, object);
        main
    }

    /// A root placing one object under one node.
    fn simple_main() -> VoxMain {
        root_main(object("body"))
    }

    /// Local-space origins at precision 2.
    const LOCAL_ORIGIN: OriginView = OriginView {
        world: false,
        precision: 2,
    };

    /// A root whose two arms both place one shared leaf node, which itself
    /// places one object: the leaf is instanced.
    fn instanced_main() -> VoxMain {
        let mut main = VoxMain::default();
        let head_id = main.retain_object(object("head")).unwrap();
        let leaf_id = main
            .retain_hierarchy_node(node("leaf", vec![], vec![head_id]))
            .unwrap();
        let arm_a_id = main
            .retain_hierarchy_node(node("armA", vec![leaf_id], vec![]))
            .unwrap();
        let arm_b_id = main
            .retain_hierarchy_node(node("armB", vec![leaf_id], vec![]))
            .unwrap();
        let root_id = main
            .retain_hierarchy_node(node("root", vec![arm_a_id, arm_b_id], vec![]))
            .unwrap();
        main.set_root_hierarchy_node_ids(vec![root_id]).unwrap();
        main
    }

    /// A root with two arms; `armA` places node `hand` (object `handMesh`) and
    /// `armB` places node `foot` (object `footMesh`). Node ids: hand 0, foot 1,
    /// armA 2, armB 3, root 4; object ids: handMesh 0, footMesh 1.
    fn pattern_main() -> VoxMain {
        let mut main = VoxMain::default();
        let hand_mesh_id = main.retain_object(object("handMesh")).unwrap();
        let foot_mesh_id = main.retain_object(object("footMesh")).unwrap();
        let hand_id = main
            .retain_hierarchy_node(node("hand", vec![], vec![hand_mesh_id]))
            .unwrap();
        let foot_id = main
            .retain_hierarchy_node(node("foot", vec![], vec![foot_mesh_id]))
            .unwrap();
        let arm_a_id = main
            .retain_hierarchy_node(node("armA", vec![hand_id], vec![]))
            .unwrap();
        let arm_b_id = main
            .retain_hierarchy_node(node("armB", vec![foot_id], vec![]))
            .unwrap();
        let root_id = main
            .retain_hierarchy_node(node("root", vec![arm_a_id, arm_b_id], vec![]))
            .unwrap();
        main.set_root_hierarchy_node_ids(vec![root_id]).unwrap();
        main
    }

    /// Adds a palette with `count` `baseColor` materials to `main`. Only the
    /// material count matters to the tree, so every color is the same.
    fn retain_palette_with_materials(main: &mut VoxMain, count: usize) -> U32Id<BVoxPalette> {
        let colors_value_pool_id =
            main.retain_value_pool(VoxValuePool::vec_4_float(vec![[0.0, 0.0, 0.0, 1.0]]).unwrap());
        let mut palette = VoxPalette::default();
        palette
            .retain_property("baseColor".to_owned(), colors_value_pool_id)
            .unwrap();

        for _ in 0..count {
            palette.retain_material(vec![U32Id::from_u32(0)]).unwrap();
        }

        main.retain_palette(palette).unwrap()
    }

    /// A root placing one object `body` that carries a layer on palette 0 (two
    /// materials) then a layer on palette 1 (three materials).
    fn palette_ref_main() -> VoxMain {
        let mut main = VoxMain::default();

        let first_palette_id = retain_palette_with_materials(&mut main, 2);

        let second_palette_id = retain_palette_with_materials(&mut main, 3);

        let mut body = VoxObject::new("body".to_owned(), TyVector3U32::new(1, 1, 1)).unwrap();
        body.retain_layer(first_palette_id).unwrap();
        body.retain_layer(second_palette_id).unwrap();
        place_under_root(&mut main, body);
        main
    }

    /// A root placing one object `body` with a distinct edit grid: build volume
    /// 6x6x6 at origin (-1, -1, -1), live voxels tight in [1, 4] on each axis, so
    /// the runtime grid is a 4x4x4 box at node-relative origin (0, 0, 0).
    fn geometry_main() -> VoxMain {
        root_main(object_live(
            "body",
            (6, 6, 6),
            (-1, -1, -1),
            (1, 1, 1),
            (4, 4, 4),
        ))
    }

    /// A root placing `body`, with `looseMesh` (object 1) an orphan no node
    /// places and `spareNode` an unplaced library node, neither a root nor a
    /// child, placing `spareChild`.
    fn unplaced_main() -> VoxMain {
        let mut main = VoxMain::default();
        let body_id = main.retain_object(object("body")).unwrap();
        main.retain_object(object("looseMesh")).unwrap();
        let spare_child_id = main.retain_object(object("spareChild")).unwrap();
        let root_id = main
            .retain_hierarchy_node(node("root", vec![], vec![body_id]))
            .unwrap();
        main.retain_hierarchy_node(node("spareNode", vec![], vec![spare_child_id]))
            .unwrap();
        main.set_root_hierarchy_node_ids(vec![root_id]).unwrap();
        main
    }

    #[test]
    fn markdown_renders_a_simple_tree() {
        let output = show(&simple_main(), &[], false, false, false);
        assert_eq!(
            output,
            "root\n\
             \u{2514} \"root\": {node: 0}\n\
             \u{20}\u{20}\u{2514} \"body\": {object: 0}\n"
        );
    }

    #[test]
    fn json_compact_renders_the_envelope_on_one_line() {
        // The section root, the node tags, and the object tags all survive as
        // records; labels are the raw names, unquoted, and every value is the
        // pre-formatted tag text.
        let options = NodeListOptions {
            layout: NodeListLayout::JsonCompact,
            ..NodeListOptions::default()
        };
        let output = node_list(&simple_main(), &options).unwrap();
        assert_eq!(
            output,
            concat!(
                r#"[{"label":"root","children":[{"label":"root","values":["{node: 0}"],"#,
                r#""children":[{"label":"body","values":["{object: 0}"]}]}]}]"#,
                "\n"
            )
        );
    }

    #[test]
    fn markdown_marks_every_instance_by_default() {
        let output = show(&instanced_main(), &[], false, false, false);
        assert_eq!(
            output,
            "root\n\
             \u{2514} \"root\": {node: 3}\n\
             \u{20}\u{20}\u{251C} \"armA\": {node: 1}\n\
             \u{20}\u{20}\u{2502} \u{2514} \"leaf\": {node: 0, instance: 0}\n\
             \u{20}\u{20}\u{2502} \u{20}\u{20}\u{2514} \"head\": {object: 0}\n\
             \u{20}\u{20}\u{2514} \"armB\": {node: 2}\n\
             \u{20}\u{20}\u{20}\u{20}\u{2514} \"leaf\": {node: 0, instance: 1}\n\
             \u{20}\u{20}\u{20}\u{20}\u{20}\u{20}\u{2514} \"head\": {object: 0}\n"
        );
    }

    #[test]
    fn collapse_instances_stubs_repeat_placements() {
        let output = show(&instanced_main(), &[], true, false, false);
        assert_eq!(
            output,
            "root\n\
             \u{2514} \"root\": {node: 3}\n\
             \u{20}\u{20}\u{251C} \"armA\": {node: 1}\n\
             \u{20}\u{20}\u{2502} \u{2514} \"leaf\": {node: 0, instance: 0}\n\
             \u{20}\u{20}\u{2502} \u{20}\u{20}\u{2514} \"head\": {object: 0}\n\
             \u{20}\u{20}\u{2514} \"armB\": {node: 2}\n\
             \u{20}\u{20}\u{20}\u{20}\u{2514} \"leaf\": {node: 0, instance: 1}\n"
        );
    }

    #[test]
    fn markdown_lists_unplaced_nodes_and_orphan_objects() {
        let output = show(&unplaced_main(), &[], false, false, false);
        assert_eq!(
            output,
            "root\n\
             \u{2514} \"root\": {node: 0}\n\
             \u{20}\u{20}\u{2514} \"body\": {object: 0}\n\
             \n\
             unplaced\n\
             \u{251C} \"spareNode\": {node: 1}\n\
             \u{2502} \u{2514} \"spareChild\": {object: 2}\n\
             \u{2514} \"looseMesh\": {object: 1}\n"
        );
    }

    #[test]
    fn a_placed_node_past_an_id_hole_lists_once_under_root() {
        // Releasing node 0 without gc leaves ids 1 and 2 live, so the root's id
        // runs past the live count.
        let mut main = VoxMain::default();
        let spare_id = main
            .retain_hierarchy_node(node("spare", vec![], vec![]))
            .unwrap();
        let child_id = main
            .retain_hierarchy_node(node("child", vec![], vec![]))
            .unwrap();
        let root_id = main
            .retain_hierarchy_node(node("root", vec![child_id], vec![]))
            .unwrap();
        main.set_root_hierarchy_node_ids(vec![root_id]).unwrap();
        main.release_hierarchy_node(spare_id).unwrap();

        let output = show(&main, &[], false, false, false);
        assert_eq!(
            output,
            "root\n\
             \u{2514} \"root\": {node: 2}\n\
             \u{20}\u{20}\u{2514} \"child\": {node: 1}\n"
        );
    }

    #[test]
    fn pattern_keeps_only_matches_and_their_ancestors() {
        // `**/hand` matches `root/armA/hand`; the `armB`/`foot` branch is pruned,
        // and the matched node's object shows.
        let output = show(&pattern_main(), &["hand"], false, false, false);
        assert_eq!(
            output,
            "root\n\
             \u{2514} \"root\": {node: 4}\n\
             \u{20}\u{20}\u{2514} \"armA\": {node: 2}\n\
             \u{20}\u{20}\u{20}\u{20}\u{2514} \"hand\": {node: 0}\n\
             \u{20}\u{20}\u{20}\u{20}\u{20}\u{20}\u{2514} \"handMesh\": {object: 0}\n"
        );
    }

    #[test]
    fn a_pattern_matching_nothing_is_an_error() {
        let result = try_show(&pattern_main(), &["missing"], false, false, false);
        assert!(result.is_err());
    }

    #[test]
    fn multiple_patterns_union_their_matches() {
        // `hand` and `foot` each select a branch; both show, objects included.
        let output = show(&pattern_main(), &["hand", "foot"], false, false, false);
        assert_eq!(
            output,
            "root\n\
             \u{2514} \"root\": {node: 4}\n\
             \u{20}\u{20}\u{251C} \"armA\": {node: 2}\n\
             \u{20}\u{20}\u{2502} \u{2514} \"hand\": {node: 0}\n\
             \u{20}\u{20}\u{2502} \u{20}\u{20}\u{2514} \"handMesh\": {object: 0}\n\
             \u{20}\u{20}\u{2514} \"armB\": {node: 3}\n\
             \u{20}\u{20}\u{20}\u{20}\u{2514} \"foot\": {node: 1}\n\
             \u{20}\u{20}\u{20}\u{20}\u{20}\u{20}\u{2514} \"footMesh\": {object: 1}\n"
        );
    }

    #[test]
    fn a_bang_pattern_deselects_a_subtree() {
        // `**` selects everything, then `!armB/` prunes the armB branch, leaving
        // only the armA branch. Git-faithful: the prune is final.
        let output = show(&pattern_main(), &["**", "!armB/"], false, false, false);
        assert_eq!(
            output,
            "root\n\
             \u{2514} \"root\": {node: 4}\n\
             \u{20}\u{20}\u{2514} \"armA\": {node: 2}\n\
             \u{20}\u{20}\u{20}\u{20}\u{2514} \"hand\": {node: 0}\n\
             \u{20}\u{20}\u{20}\u{20}\u{20}\u{20}\u{2514} \"handMesh\": {object: 0}\n"
        );
    }

    #[test]
    fn an_object_pattern_selects_the_object_and_shows_its_ancestors() {
        // `**/footMesh` selects only that object; its node chain shows as context
        // even though no node matched.
        let output = show(&pattern_main(), &["**/footMesh"], false, false, false);
        assert_eq!(
            output,
            "root\n\
             \u{2514} \"root\": {node: 4}\n\
             \u{20}\u{20}\u{2514} \"armB\": {node: 3}\n\
             \u{20}\u{20}\u{20}\u{20}\u{2514} \"foot\": {node: 1}\n\
             \u{20}\u{20}\u{20}\u{20}\u{20}\u{20}\u{2514} \"footMesh\": {object: 1}\n"
        );
    }

    #[test]
    fn an_orphan_object_is_selectable_by_name() {
        // The orphan object matches; nothing else does, so only it shows.
        let output = show(&unplaced_main(), &["looseMesh"], false, false, false);
        assert_eq!(
            output,
            "unplaced\n\
             \u{2514} \"looseMesh\": {object: 1}\n"
        );
    }

    #[test]
    fn collapse_ancestors_hides_the_chain_above_a_match() {
        // The ancestor chain `root/armA` is replaced by one marker; no section
        // header, since the match is shown flat.
        let output = show(&pattern_main(), &["hand"], false, true, false);
        assert_eq!(
            output,
            "\u{2514} ancestors\n\
             \u{20}\u{20}\u{2514} \"hand\": {node: 0}\n\
             \u{20}\u{20}\u{20}\u{20}\u{2514} \"handMesh\": {object: 0}\n"
        );
    }

    #[test]
    fn collapse_descendants_hides_the_subtree_below_a_match() {
        let output = show(&pattern_main(), &["hand"], false, false, true);
        assert_eq!(
            output,
            "root\n\
             \u{2514} \"root\": {node: 4}\n\
             \u{20}\u{20}\u{2514} \"armA\": {node: 2}\n\
             \u{20}\u{20}\u{20}\u{20}\u{2514} \"hand\": {node: 0}\n\
             \u{20}\u{20}\u{20}\u{20}\u{20}\u{20}\u{2514} descendants\n"
        );
    }

    #[test]
    fn collapse_ancestors_and_descendants_combine() {
        let output = show(&pattern_main(), &["hand"], false, true, true);
        assert_eq!(
            output,
            "\u{2514} ancestors\n\
             \u{20}\u{20}\u{2514} \"hand\": {node: 0}\n\
             \u{20}\u{20}\u{20}\u{20}\u{2514} descendants\n"
        );
    }

    #[test]
    fn collapse_ancestors_prints_match_roots_in_render_order() {
        // A node's child-node subtrees render before its child objects, so the
        // matched node `a` leads the matched object `o`.
        let mut main = VoxMain::default();
        let o_id = main.retain_object(object("o")).unwrap();
        let a_id = main
            .retain_hierarchy_node(node("a", vec![], vec![]))
            .unwrap();
        let root_id = main
            .retain_hierarchy_node(node("root", vec![a_id], vec![o_id]))
            .unwrap();
        main.set_root_hierarchy_node_ids(vec![root_id]).unwrap();

        let output = show(&main, &["a", "o"], false, true, false);
        assert_eq!(
            output,
            "\u{251C} ancestors\n\
             \u{2502} \u{2514} \"a\": {node: 0}\n\
             \u{2514} ancestors\n\
             \u{20}\u{20}\u{2514} \"o\": {object: 0}\n"
        );
    }

    #[test]
    fn collapse_ancestors_prints_an_empty_named_child_once() {
        // Empty names collapse the object's path onto its parent node's, so
        // match-rootness must come from the parent link, not the path.
        let mut main = VoxMain::default();
        let body_id = main.retain_object(object("")).unwrap();
        let root_id = main
            .retain_hierarchy_node(node("", vec![], vec![body_id]))
            .unwrap();
        main.set_root_hierarchy_node_ids(vec![root_id]).unwrap();

        let output = show(&main, &["*"], false, true, false);
        assert_eq!(
            output,
            "\u{2514} \"\": {node: 0}\n\
             \u{20}\u{20}\u{2514} \"\": {object: 0}\n"
        );
    }

    #[test]
    fn transforms_local_prepend_the_node_transform() {
        let mut main = VoxMain::default();
        let body_id = main.retain_object(object("body")).unwrap();
        let root_id = main
            .retain_hierarchy_node(node_xf(
                "root",
                xf((1.0, 2.0, 3.0), 90.0, (1.0, 1.0, 1.0)),
                vec![],
                vec![body_id],
            ))
            .unwrap();
        main.set_root_hierarchy_node_ids(vec![root_id]).unwrap();

        let view = TransformView {
            world: false,
            degrees: true,
            precision: 2,
        };
        let output = render_views(
            &main,
            NodeListViews {
                transforms: Some(view),
                ..NodeListViews::default()
            },
        );
        assert_eq!(
            output,
            "root\n\
             \u{2514} \"root\": {node: 0}\n\
             \u{20}\u{20}\u{251C} transform\n\
             \u{20}\u{20}\u{2502} \u{251C} position: [1.00, 2.00, 3.00]\n\
             \u{20}\u{20}\u{2502} \u{251C} rotation: [0.00, 0.00, 90.00]\n\
             \u{20}\u{20}\u{2502} \u{2514} scale: [1.00, 1.00, 1.00]\n\
             \u{20}\u{20}\u{2514} \"body\": {object: 0}\n"
        );
    }

    #[test]
    fn edit_and_runtime_geometry_render_all_six_rows() {
        // Every geometry flag on, at precision 2 in local space. Edit is the
        // 6x6x6 build volume at origin (-1, -1, -1); runtime is the tight 4x4x4
        // live box, node-relative origin (0, 0, 0).
        let views = NodeListViews {
            edit_origins: Some(LOCAL_ORIGIN),
            edit_bounds: Some(2),
            edit_extents: Some(2),
            runtime_origins: Some(LOCAL_ORIGIN),
            runtime_bounds: Some(2),
            runtime_extents: Some(2),
            ..NodeListViews::default()
        };
        let output = render_views(&geometry_main(), views);
        assert_eq!(
            output,
            "root\n\
             \u{2514} \"root\": {node: 0}\n\
             \u{20}\u{20}\u{2514} \"body\": {object: 0}\n\
             \u{20}\u{20}\u{20}\u{20}\u{251C} edit-origin: [-1.00, -1.00, -1.00]\n\
             \u{20}\u{20}\u{20}\u{20}\u{251C} edit-bounds\n\
             \u{20}\u{20}\u{20}\u{20}\u{2502} \u{251C} min: [-1.00, -1.00, -1.00]\n\
             \u{20}\u{20}\u{20}\u{20}\u{2502} \u{2514} max: [5.00, 5.00, 5.00]\n\
             \u{20}\u{20}\u{20}\u{20}\u{251C} edit-extents: [6.00, 6.00, 6.00]\n\
             \u{20}\u{20}\u{20}\u{20}\u{251C} runtime-origin: [0.00, 0.00, 0.00]\n\
             \u{20}\u{20}\u{20}\u{20}\u{251C} runtime-bounds\n\
             \u{20}\u{20}\u{20}\u{20}\u{2502} \u{251C} min: [0.00, 0.00, 0.00]\n\
             \u{20}\u{20}\u{20}\u{20}\u{2502} \u{2514} max: [4.00, 4.00, 4.00]\n\
             \u{20}\u{20}\u{20}\u{20}\u{2514} runtime-extents: [4.00, 4.00, 4.00]\n"
        );
    }

    #[test]
    fn edit_geometry_is_null_without_an_authoring_margin() {
        // A 2x2x2 object fully live from the corner: build volume equals the tight
        // extent, so it has no distinct edit grid and every edit row is `null`.
        let main = root_main(object_live(
            "body",
            (2, 2, 2),
            (0, 0, 0),
            (0, 0, 0),
            (1, 1, 1),
        ));

        let views = NodeListViews {
            edit_origins: Some(LOCAL_ORIGIN),
            edit_bounds: Some(2),
            edit_extents: Some(2),
            runtime_extents: Some(2),
            ..NodeListViews::default()
        };
        let output = render_views(&main, views);
        assert!(
            output.contains("edit-origin: null"),
            "output was:\n{output}"
        );
        assert!(
            output.contains("edit-bounds: null"),
            "output was:\n{output}"
        );
        assert!(
            output.contains("edit-extents: null"),
            "output was:\n{output}"
        );
        assert!(
            output.contains("runtime-extents: [2.00, 2.00, 2.00]"),
            "output was:\n{output}"
        );
    }

    #[test]
    fn runtime_geometry_is_a_zero_box_at_the_origin_for_an_empty_object() {
        // A 3x3x3 build volume at origin (-1, -1, -1) with no live voxels: the
        // runtime grid is a zero-size box at that origin, never `null`, while the
        // edit rows read the build volume.
        let mut body = VoxObject::new("body".to_owned(), TyVector3U32::new(3, 3, 3)).unwrap();
        body.set_origin(TyVector3I32::new(-1, -1, -1));
        let main = root_main(body);

        let views = NodeListViews {
            edit_extents: Some(2),
            runtime_origins: Some(LOCAL_ORIGIN),
            runtime_bounds: Some(2),
            runtime_extents: Some(2),
            ..NodeListViews::default()
        };
        let output = render_views(&main, views);
        assert_eq!(
            output,
            "root\n\
             \u{2514} \"root\": {node: 0}\n\
             \u{20}\u{20}\u{2514} \"body\": {object: 0}\n\
             \u{20}\u{20}\u{20}\u{20}\u{251C} edit-extents: [3.00, 3.00, 3.00]\n\
             \u{20}\u{20}\u{20}\u{20}\u{251C} runtime-origin: [-1.00, -1.00, -1.00]\n\
             \u{20}\u{20}\u{20}\u{20}\u{251C} runtime-bounds\n\
             \u{20}\u{20}\u{20}\u{20}\u{2502} \u{251C} min: [-1.00, -1.00, -1.00]\n\
             \u{20}\u{20}\u{20}\u{20}\u{2502} \u{2514} max: [-1.00, -1.00, -1.00]\n\
             \u{20}\u{20}\u{20}\u{20}\u{2514} runtime-extents: [0.00, 0.00, 0.00]\n"
        );
    }

    #[test]
    fn runtime_origins_world_apply_the_node_transform() {
        // A unit object fully live at the grid corner under a node translated to
        // +10x. Its runtime origin is (0, 0, 0) locally, (10, 0, 0) in world.
        let mut main = VoxMain::default();
        let body_id = main
            .retain_object(object_live(
                "body",
                (1, 1, 1),
                (0, 0, 0),
                (0, 0, 0),
                (0, 0, 0),
            ))
            .unwrap();
        let root_id = main
            .retain_hierarchy_node(node_xf(
                "root",
                xf((10.0, 0.0, 0.0), 0.0, (1.0, 1.0, 1.0)),
                vec![],
                vec![body_id],
            ))
            .unwrap();
        main.set_root_hierarchy_node_ids(vec![root_id]).unwrap();

        let local = render_views(
            &main,
            NodeListViews {
                runtime_origins: Some(LOCAL_ORIGIN),
                ..NodeListViews::default()
            },
        );
        assert!(
            local.contains("runtime-origin: [0.00, 0.00, 0.00]"),
            "output was:\n{local}"
        );

        let world = render_views(
            &main,
            NodeListViews {
                runtime_origins: Some(OriginView {
                    world: true,
                    precision: 2,
                }),
                ..NodeListViews::default()
            },
        );
        assert!(
            world.contains("runtime-origin: [10.00, 0.00, 0.00]"),
            "output was:\n{world}"
        );
    }

    #[test]
    fn transforms_world_composes_the_parent_chain() {
        // A child at local +1x under a parent translated to +10x sits at world
        // +11x.
        let mut main = VoxMain::default();
        let body_id = main.retain_object(object("body")).unwrap();
        let child_id = main
            .retain_hierarchy_node(node_xf(
                "child",
                xf((1.0, 0.0, 0.0), 0.0, (1.0, 1.0, 1.0)),
                vec![],
                vec![body_id],
            ))
            .unwrap();
        let root_id = main
            .retain_hierarchy_node(node_xf(
                "root",
                xf((10.0, 0.0, 0.0), 0.0, (1.0, 1.0, 1.0)),
                vec![child_id],
                vec![],
            ))
            .unwrap();
        main.set_root_hierarchy_node_ids(vec![root_id]).unwrap();

        let view = TransformView {
            world: true,
            degrees: false,
            precision: 2,
        };
        let output = render_views(
            &main,
            NodeListViews {
                transforms: Some(view),
                ..NodeListViews::default()
            },
        );
        assert!(
            output.contains("position: [11.00, 0.00, 0.00]"),
            "output was:\n{output}"
        );
    }

    #[test]
    fn layers_are_an_empty_array_when_an_object_has_none() {
        // `simple_main`'s `body` has no layer, so the subtree collapses to an
        // empty array rather than a childless header.
        let output = render_views(
            &simple_main(),
            NodeListViews {
                layers: true,
                ..NodeListViews::default()
            },
        );
        assert_eq!(
            output,
            "root\n\
             \u{2514} \"root\": {node: 0}\n\
             \u{20}\u{20}\u{2514} \"body\": {object: 0}\n\
             \u{20}\u{20}\u{20}\u{20}\u{2514} layers: []\n"
        );
    }

    #[test]
    fn layers_follow_the_geometry_rows_under_an_object() {
        // With geometry rows and layers all on, layers is the last child, so
        // the rows keep their non-last connectors, and the voxel count
        // precedes the layers, matching info's voxels-then-layers order. Each
        // layer lists its palette's material count.
        let output = render_views(
            &palette_ref_main(),
            NodeListViews {
                edit_extents: Some(2),
                voxel_counts: true,
                layers: true,
                ..NodeListViews::default()
            },
        );
        assert_eq!(
            output,
            "root\n\
             \u{2514} \"root\": {node: 0}\n\
             \u{20}\u{20}\u{2514} \"body\": {object: 0}\n\
             \u{20}\u{20}\u{20}\u{20}\u{251C} edit-extents: [1.00, 1.00, 1.00]\n\
             \u{20}\u{20}\u{20}\u{20}\u{251C} voxel-count: 0\n\
             \u{20}\u{20}\u{20}\u{20}\u{2514} layers\n\
             \u{20}\u{20}\u{20}\u{20}\u{20}\u{20}\u{251C} 0: {materials: 2}\n\
             \u{20}\u{20}\u{20}\u{20}\u{20}\u{20}\u{2514} 1: {materials: 3}\n"
        );
    }

    #[test]
    fn voxel_counts_report_the_filled_voxel_count() {
        // `geometry_main`'s body fills the tight [1, 4] box on each axis, a
        // 4x4x4 block of 64 live voxels.
        let output = render_views(
            &geometry_main(),
            NodeListViews {
                voxel_counts: true,
                ..NodeListViews::default()
            },
        );
        assert_eq!(
            output,
            "root\n\
             \u{2514} \"root\": {node: 0}\n\
             \u{20}\u{20}\u{2514} \"body\": {object: 0}\n\
             \u{20}\u{20}\u{20}\u{20}\u{2514} voxel-count: 64\n"
        );
    }
}
