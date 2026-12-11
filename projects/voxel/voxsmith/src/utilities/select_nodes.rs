use crate::{
    Result,
    utilities::{IdSelector, is_node_path_match, node_paths},
};
use branded_id::U32Id;
use pathspec::GitIgnoreRegex;
use std::collections::HashSet;
use voxcore::{BVoxHierarchyNode, Error as VoxError, VoxExt, VoxMain};

type NodeId = U32Id<BVoxHierarchyNode>;

/// Resolves node selectors against `main` to the matching hierarchy node ids,
/// in document order and deduplicated. An id selector picks nodes by id and
/// errors on an id `main` lacks. A path glob matches hierarchy paths with the
/// gitignore engine. A match selects that node alone, and an excluded node
/// blocks every node below it. A node reached through several parents matches when any of its paths
/// does. With neither selector every node matches. The caller decides how many
/// matches are acceptable.
pub fn select_nodes<T: VoxExt>(
    main: &VoxMain<T>,
    select: &[String],
    select_index: &[IdSelector<BVoxHierarchyNode>],
) -> Result<Vec<U32Id<BVoxHierarchyNode>>> {
    for selector in select_index {
        if let Some(node_id) = selector.first_missing(|id| main.hierarchy_node(id).is_some()) {
            return Err(VoxError::UnknownHierarchyNode { node_id }.into());
        }
    }

    let all = select.is_empty() && select_index.is_empty();

    let by_path: HashSet<NodeId> = if select.is_empty() {
        HashSet::new()
    } else {
        let patterns = GitIgnoreRegex::from_spans_ignore_inert(select)?;

        node_paths(main)
            .into_iter()
            .filter(|node_path| is_node_path_match(&patterns, &node_path.path))
            .map(|node_path| node_path.node_id)
            .collect()
    };

    Ok(main
        .iter_hierarchy_nodes()
        .map(|(node_id, _)| node_id)
        .filter(|&node_id| {
            all || by_path.contains(&node_id)
                || select_index
                    .iter()
                    .any(|selector| selector.contains(node_id))
        })
        .collect())
}

#[cfg(test)]
mod tests {
    use crate::{
        test_utilities::node_id,
        utilities::{
            IdSelector,
            select_nodes::{NodeId, select_nodes},
        },
    };
    use voxcore::VoxMain;

    fn globs(patterns: &[&str]) -> Vec<String> {
        patterns.iter().map(|pattern| pattern.to_string()).collect()
    }

    /// `house` holds `door`, which holds `knob`. `garage` also holds `door`.
    fn scene() -> (VoxMain, [NodeId; 4]) {
        let mut main = VoxMain::default();

        let knob_id = node_id(&mut main, "knob", vec![], vec![]);
        let door_id = node_id(&mut main, "door", vec![knob_id], vec![]);
        let house_id = node_id(&mut main, "house", vec![door_id], vec![]);
        let garage_id = node_id(&mut main, "garage", vec![door_id], vec![]);
        main.push_root_hierarchy_node_id(house_id).unwrap();
        main.push_root_hierarchy_node_id(garage_id).unwrap();

        (main, [knob_id, door_id, house_id, garage_id])
    }

    #[test]
    fn no_selectors_select_every_node() {
        let (main, ids) = scene();

        assert_eq!(select_nodes(&main, &[], &[]).unwrap(), ids);
    }

    #[test]
    fn select_index_picks_by_id() {
        let (main, [_, door_id, ..]) = scene();

        assert_eq!(
            select_nodes(&main, &[], &[IdSelector::id(door_id)]).unwrap(),
            [door_id]
        );
    }

    #[test]
    fn select_index_errors_on_an_id_the_main_lacks() {
        let (mut main, [knob_id, ..]) = scene();

        let loose_id = node_id(&mut main, "loose", vec![], vec![]);

        main.release_hierarchy_node(loose_id).unwrap();

        let range = IdSelector::range(knob_id..=loose_id).unwrap();

        assert_eq!(
            select_nodes(&main, &[], &[range]).unwrap_err().to_string(),
            "hierarchy node 4 is not one of this state's"
        );
    }

    #[test]
    fn a_glob_selects_the_node_alone() {
        let (main, [_, _, house_id, _]) = scene();

        assert_eq!(
            select_nodes(&main, &globs(&["house"]), &[]).unwrap(),
            [house_id]
        );
    }

    #[test]
    fn a_node_reached_twice_counts_once() {
        let (main, [_, door_id, ..]) = scene();

        assert_eq!(
            select_nodes(&main, &globs(&["door"]), &[]).unwrap(),
            [door_id]
        );
    }

    #[test]
    fn a_node_matches_through_any_of_its_paths() {
        let (main, [_, door_id, ..]) = scene();

        // The `house` path is subtracted, but the `garage` path still matches.
        assert_eq!(
            select_nodes(&main, &globs(&["door", "!house/door"]), &[]).unwrap(),
            [door_id]
        );
    }

    #[test]
    fn an_excluded_node_blocks_what_is_below_it() {
        let (main, _) = scene();

        // `knob` is re-included after `door` is excluded, but git semantics
        // keep it out along both paths.
        assert_eq!(
            select_nodes(&main, &globs(&["!door/", "knob"]), &[]).unwrap(),
            Vec::<NodeId>::new()
        );
    }

    #[test]
    fn selectors_union_and_deduplicate() {
        let (main, [knob_id, door_id, ..]) = scene();

        assert_eq!(
            select_nodes(&main, &globs(&["knob", "door"]), &[IdSelector::id(knob_id)]).unwrap(),
            [knob_id, door_id]
        );
    }
}
