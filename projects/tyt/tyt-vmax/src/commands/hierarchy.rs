use crate::{Dependencies, Error, ResolvedNodeTransform, Result, VMaxSceneNode};
use branded_id::U32Id;
use clap::Parser;
use std::{
    collections::HashMap,
    io::{Error as IOError, ErrorKind},
    iter,
    path::PathBuf,
    result::Result as StdResult,
};
use treegrid::{
    BTreeGridNode, TreeGrid, TreeGridBoxHierarchyOptions, TreeGridLabel,
    TreeGridRenderBoxHierarchy, TreeGridValue,
};
use treeselect::TreeSelection;

/// A node id in the [`TreeGrid`] being populated, distinct from the scene's
/// `usize` node indices.
type GridNodeId = U32Id<BTreeGridNode>;

/// The largest `--show-*` precision accepted, keeping float formatting below
/// the width the standard formatter can represent.
const MAX_PRECISION: usize = 255;

/// Prints the Voxel Max hierarchy as a box-glyph tree, optionally filtered to
/// selected nodes and their subtrees.
#[derive(Clone, Debug, Parser)]
#[command(name = "hierarchy")]
pub struct Hierarchy {
    /// The input `.vmax` package directory.
    #[arg(value_name = "input-vmax")]
    input_vmax: PathBuf,

    /// Gitignore-style patterns selecting hierarchy paths. When given, only
    /// matched nodes and their ancestors print, and a matched group brings in
    /// its whole subtree. A bare name matches at any depth, a slashed pattern
    /// anchors to a scene root, a trailing `/` matches groups only, and a
    /// leading `!` deselects. With none given, the whole hierarchy prints.
    #[arg(value_name = "pattern")]
    select: Vec<String>,

    /// Hides the ancestor chain above each match behind an `ancestors` marker.
    /// Requires a `pattern`.
    #[arg(
        value_name = "collapse-ancestors",
        long = "collapse-ancestors",
        requires = "select"
    )]
    collapse_ancestors: bool,

    /// Hides the descendants of each match behind a `descendants` marker.
    /// Requires a `pattern`.
    #[arg(
        value_name = "collapse-descendants",
        long = "collapse-descendants",
        requires = "select"
    )]
    collapse_descendants: bool,

    /// Prepends each node's transform, with rotation as Euler angles, as a
    /// nested subtree. An optional `=<space>,<rot-unit>,<precision>` sets the
    /// view, each part optional: `space` is `local` (default) or `world`,
    /// `rot-unit` is `rad` (default) or `deg`, and `precision` is the decimal
    /// places (default `2`).
    #[arg(
        value_name = "view",
        long = "show-transforms",
        num_args = 0..=1,
        require_equals = true,
        default_missing_value = "",
        value_parser = parse_transform_view
    )]
    show_transforms: Option<TransformView>,

    /// Appends each node's authored voxel bounds as a `min`/`max` subtree, for
    /// nodes that have them. An optional `=<precision>` sets the decimal places
    /// (default `2`).
    #[arg(
        value_name = "precision",
        long = "show-bounds",
        num_args = 0..=1,
        require_equals = true,
        default_missing_value = "",
        value_parser = parse_precision
    )]
    show_bounds: Option<usize>,
}

impl Hierarchy {
    /// Prints the scene hierarchy as a tree.
    pub fn execute(self, dependencies: impl Dependencies) -> Result<()> {
        let bytes = dependencies.read_file(&self.input_vmax.join("scene.json"))?;
        let nodes = dependencies.scene_nodes(&bytes)?;

        // Child indices keyed by parent id (`None` at the root), sorted by name.
        let mut by_parent: HashMap<Option<&str>, Vec<usize>> = HashMap::new();
        for (index, node) in nodes.iter().enumerate() {
            by_parent
                .entry(node.parent_id.as_deref())
                .or_default()
                .push(index);
        }
        for kids in by_parent.values_mut() {
            kids.sort_by(|&a, &b| nodes[a].name.cmp(&nodes[b].name));
        }
        let kids_of =
            |parent_id: Option<&str>| by_parent.get(&parent_id).cloned().unwrap_or_default();
        let roots = kids_of(None);
        let children: Vec<Vec<usize>> = nodes.iter().map(|node| kids_of(Some(&node.id))).collect();

        // Each reachable node's path, parent index, and pre-order listing.
        let mut path_of = vec![String::new(); nodes.len()];
        let mut parent_of = vec![None; nodes.len()];
        let mut reachable = Vec::new();
        let mut pending: Vec<(usize, Option<usize>)> =
            roots.iter().rev().map(|&root| (root, None)).collect();
        while let Some((index, parent)) = pending.pop() {
            // Only a duplicate id can make a node its own descendant.
            if iter::successors(parent, |&ancestor| parent_of[ancestor]).any(|a| a == index) {
                return Err(Error::IO(IOError::new(
                    ErrorKind::InvalidData,
                    format!("scene node {} is its own ancestor", nodes[index].id),
                )));
            }
            let name = &nodes[index].name;
            let prefix = parent.map_or("", |parent| path_of[parent].as_str());
            path_of[index] = if prefix.is_empty() {
                name.clone()
            } else {
                format!("{prefix}/{name}")
            };
            parent_of[index] = parent;
            reachable.push(index);
            pending.extend(children[index].iter().rev().map(|&kid| (kid, Some(index))));
        }

        // Without patterns every node is selected.
        let selection = if self.select.is_empty() {
            TreeSelection::from_matches(vec![true; nodes.len()], &parent_of)
        } else {
            select_nodes(
                &dependencies,
                &self.select,
                &nodes,
                &path_of,
                &parent_of,
                &reachable,
            )?
        };

        // Resolve the local or world transform per node up front, while
        // `parent_of` is still in hand, so the renderer just formats them.
        let transforms = self
            .show_transforms
            .map(|view| dependencies.resolve_node_transforms(&nodes, &parent_of, view.world))
            .unwrap_or_default();

        let mut builder = Builder {
            nodes: &nodes,
            roots: &roots,
            children: &children,
            parent_of: &parent_of,
            reachable: &reachable,
            selection,
            collapse_descendants: self.collapse_descendants,
            show_transforms: self.show_transforms,
            transforms,
            show_bounds: self.show_bounds,
            grid: TreeGrid::new(),
        };

        if self.collapse_ancestors {
            builder.build_collapsed_ancestors();
        } else {
            builder.build_tree();
        }

        let output = builder
            .grid
            .render_box_hierarchy(&TreeGridBoxHierarchyOptions::default());
        dependencies.write_stdout(output.as_bytes())?;
        Ok(())
    }
}

/// Resolves the selection patterns into a [`TreeSelection`] over the node
/// indices. Keying on index, not path, keeps same-name siblings distinct.
fn select_nodes(
    dependencies: &impl Dependencies,
    select: &[String],
    nodes: &[VMaxSceneNode],
    path_of: &[String],
    parent_of: &[Option<usize>],
    reachable: &[usize],
) -> Result<TreeSelection> {
    let candidates: Vec<(&str, bool)> = reachable
        .iter()
        .map(|&index| (path_of[index].as_str(), nodes[index].is_group))
        .collect();
    let patterns: Vec<&str> = select.iter().map(String::as_str).collect();
    let matched = dependencies.match_subtrees(&patterns, &candidates)?;

    if !matched.contains(&true) {
        return Err(Error::IO(IOError::new(
            ErrorKind::NotFound,
            format!("no node or object matched any of: {}", select.join(", ")),
        )));
    }

    // Scatter the reachable-aligned flags over the full node index range.
    let mut scattered = vec![false; nodes.len()];
    for (&index, &is_matched) in reachable.iter().zip(matched.iter()) {
        scattered[index] = is_matched;
    }

    Ok(TreeSelection::from_matches(scattered, parent_of))
}

/// Resolved `--show-transforms` view: the space, rotation unit, and precision
/// to render each node's transform in.
#[derive(Clone, Copy, Debug)]
struct TransformView {
    /// Render in world space rather than local.
    world: bool,

    /// Render rotation in degrees rather than radians.
    degrees: bool,

    /// Decimal places for each component.
    precision: usize,
}

/// Parses a `--show-transforms` view packed into one `=`-attached value as
/// `space,rot-unit,precision`, each part optional and defaulting to `local`,
/// `rad`, and `2`. Packing keeps the variadic `select` patterns from being
/// swallowed as flag values.
fn parse_transform_view(packed: &str) -> StdResult<TransformView, String> {
    let parts: Vec<&str> = packed.split(',').collect();
    let part = |index: usize| parts.get(index).copied().unwrap_or_default();
    Ok(TransformView {
        world: parse_space(part(0))?,
        degrees: parse_rot_unit(part(1))?,
        precision: parse_precision(part(2))?,
    })
}

/// Parses the packed `space`: `local` (also empty) or `world`.
fn parse_space(value: &str) -> StdResult<bool, String> {
    match value {
        "" | "local" => Ok(false),
        "world" => Ok(true),
        other => Err(format!("space must be 'local' or 'world', got '{other}'")),
    }
}

/// Parses the packed `rot-unit`: `rad` (also empty) or `deg`.
fn parse_rot_unit(value: &str) -> StdResult<bool, String> {
    match value {
        "" | "rad" => Ok(false),
        "deg" => Ok(true),
        other => Err(format!("rot-unit must be 'rad' or 'deg', got '{other}'")),
    }
}

/// Parses a precision, a non-negative integer defaulting to 2 when empty and
/// capped at [`MAX_PRECISION`].
fn parse_precision(value: &str) -> StdResult<usize, String> {
    let precision = match value {
        "" => 2,

        text => text
            .parse::<usize>()
            .map_err(|error| format!("precision must be a non-negative integer: {error}"))?,
    };

    if precision > MAX_PRECISION {
        return Err(format!("precision must be at most {MAX_PRECISION}"));
    }

    Ok(precision)
}

/// Populates the filtered hierarchy tree into a [`TreeGrid`]. The selection
/// holds node indices, so same-name siblings never conflate.
struct Builder<'a> {
    nodes: &'a [VMaxSceneNode],

    roots: &'a [usize],

    children: &'a [Vec<usize>],

    parent_of: &'a [Option<usize>],

    reachable: &'a [usize],

    selection: TreeSelection,

    collapse_descendants: bool,

    show_transforms: Option<TransformView>,

    transforms: Vec<ResolvedNodeTransform>,

    show_bounds: Option<usize>,

    grid: TreeGrid,
}

impl Builder<'_> {
    /// Adds every visible root subtree in order.
    fn build_tree(&mut self) {
        for &root in self.roots {
            if self.will_show(root) {
                self.build_node(root, None);
            }
        }
    }

    /// Adds each match root, in pre-order, as a flat root list, behind an
    /// `ancestors` marker root when its ancestor chain is hidden.
    fn build_collapsed_ancestors(&mut self) {
        for &node in self.reachable {
            if !self.is_match_root(node) {
                continue;
            }
            let parent = self.parent_of[node]
                .is_some()
                .then(|| self.grid.retain_root(TreeGridLabel::bare("ancestors")));
            self.build_node(node, parent);
        }
    }

    /// Adds `index`'s node, then its transform and bounds subtrees, then the
    /// visible children or a `descendants` marker.
    fn build_node(&mut self, index: usize, parent: Option<GridNodeId>) {
        let (name, is_group) = {
            let node = &self.nodes[index];
            (node.name.clone(), node.is_group)
        };

        let grid_node = self.retain_node(parent, TreeGridLabel::bare(name));
        let kind = if is_group { "(Group)" } else { "(Object)" };
        self.grid.node_mut(grid_node).annotation = Some(kind.to_owned());

        if let Some(view) = self.show_transforms {
            self.build_transform(index, grid_node, view);
        }
        if let Some(precision) = self.show_bounds
            && let Some(bounds) = self.nodes[index].bounds
        {
            self.build_bounds(grid_node, bounds, precision);
        }

        if is_group {
            let kids: Vec<usize> = self.children[index]
                .iter()
                .copied()
                .filter(|&kid| self.will_show(kid))
                .collect();

            if self.collapse_descendants && self.is_match_root(index) && !kids.is_empty() {
                self.grid
                    .retain_child(grid_node, TreeGridLabel::bare("descendants"));
            } else {
                for kid in kids {
                    self.build_node(kid, Some(grid_node));
                }
            }
        }
    }

    /// Retains a node under `parent`, or as a grid root when there is none.
    fn retain_node(&mut self, parent: Option<GridNodeId>, label: TreeGridLabel) -> GridNodeId {
        match parent {
            Some(parent) => self.grid.retain_child(parent, label),
            None => self.grid.retain_root(label),
        }
    }

    /// Retains a leaf under `parent` carrying one pre-formatted value.
    fn retain_value_leaf(&mut self, parent: GridNodeId, label: &str, text: String) {
        let leaf = self.grid.retain_child(parent, TreeGridLabel::bare(label));
        self.grid.push_value(leaf, TreeGridValue::new(text));
    }

    /// Whether `index` renders:
    ///
    /// 1. A group: renders when it or any node under it matched the patterns.
    /// 2. An object: renders only when it matched the patterns.
    fn will_show(&self, index: usize) -> bool {
        if self.nodes[index].is_group {
            self.selection.visible()[index]
        } else {
            self.selection.selected()[index]
        }
    }

    /// Whether `index` is a match root of the selection.
    fn is_match_root(&self, index: usize) -> bool {
        self.selection.match_roots().binary_search(&index).is_ok()
    }

    fn build_transform(&mut self, index: usize, parent: GridNodeId, view: TransformView) {
        let resolved = self.transforms[index];

        // The resolved rotation is euler radians; scale it to degrees
        // on request.
        let rotation = if view.degrees {
            resolved.rotation.map(f64::to_degrees)
        } else {
            resolved.rotation
        };

        let precision = view.precision;
        let subtree = self
            .grid
            .retain_child(parent, TreeGridLabel::bare("transform"));
        self.retain_value_leaf(subtree, "position", fmt3(resolved.position, precision));
        self.retain_value_leaf(subtree, "rotation", fmt3(rotation, precision));
        self.retain_value_leaf(subtree, "scale", fmt3(resolved.scale, precision));
    }

    fn build_bounds(
        &mut self,
        parent: GridNodeId,
        (min, max): ([f64; 3], [f64; 3]),
        precision: usize,
    ) {
        let subtree = self
            .grid
            .retain_child(parent, TreeGridLabel::bare("bounds"));
        self.retain_value_leaf(subtree, "min", fmt3(min, precision));
        self.retain_value_leaf(subtree, "max", fmt3(max, precision));
    }
}

/// Formats a 3-vector as `[x, y, z]` with `precision` decimals.
fn fmt3(v: [f64; 3], precision: usize) -> String {
    format!(
        "[{:.prec$}, {:.prec$}, {:.prec$}]",
        v[0],
        v[1],
        v[2],
        prec = precision
    )
}

#[cfg(test)]
mod tests {
    use crate::commands::hierarchy::{Hierarchy, parse_transform_view};
    use clap::Parser;

    #[test]
    fn bare_view_flags_default_and_leave_patterns_alone() {
        let args = [
            "hierarchy",
            "in.vmax",
            "--show-transforms",
            "--show-bounds",
            "pattern",
        ];
        let hierarchy = Hierarchy::try_parse_from(args).unwrap();
        let view = hierarchy.show_transforms.unwrap();
        assert!(!view.world && !view.degrees && view.precision == 2);
        assert_eq!(hierarchy.show_bounds, Some(2));
        assert_eq!(hierarchy.select, ["pattern"]);
    }

    #[test]
    fn transform_view_parses_the_packed_parts() {
        let view = parse_transform_view("world,deg,4").unwrap();
        assert!(view.world && view.degrees && view.precision == 4);
    }

    #[test]
    fn transform_view_fills_defaults_for_omitted_parts() {
        // An empty middle part keeps the default rotation unit.
        let view = parse_transform_view("world,,3").unwrap();
        assert!(view.world && !view.degrees && view.precision == 3);
    }

    #[test]
    fn a_bad_space_unit_or_precision_is_an_error() {
        assert!(parse_transform_view("sideways").is_err());
        assert!(parse_transform_view("local,turns").is_err());
        assert!(parse_transform_view("local,rad,-1").is_err());
    }
}
