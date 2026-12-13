use crate::operations::animation::AnimationListLayout;
use branded_id::U32Id;
use treegrid::{
    TreeGrid, TreeGridBoxHierarchyOptions, TreeGridJsonValue, TreeGridJsonValueCells,
    TreeGridLabel, TreeGridRecordsTableOptions, TreeGridRenderBoxHierarchy,
    TreeGridRenderBoxTables, TreeGridRenderJson, TreeGridRenderMdTables, TreeGridTableShape,
    TreeGridTableShapeKind,
};
use voxcore::{BVoxClip, VoxClip, VoxExt, VoxMain};

/// Renders an overview of each clip in `clip_ids` in `layout`. Every id in
/// `clip_ids` must be one of `main`'s clips.
pub fn animation_list<T: VoxExt>(
    main: &VoxMain<T>,
    clip_ids: &[U32Id<BVoxClip>],
    layout: AnimationListLayout,
) -> String {
    let grid = build_grid(main, clip_ids);

    match layout {
        AnimationListLayout::BoxHierarchy => {
            grid.render_box_hierarchy(&TreeGridBoxHierarchyOptions::default().with_bare_roots(true))
        }

        AnimationListLayout::BoxTables => grid.render_box_tables(TreeGridTableShapeKind::Records),

        AnimationListLayout::JsonCompact => grid.render_json_compact(),

        AnimationListLayout::JsonPretty => grid.render_json_pretty(),

        AnimationListLayout::MdTables => grid.render_md_tables(&TreeGridTableShape::Records(
            TreeGridRecordsTableOptions::default(),
        )),
    }
}

fn build_grid<T: VoxExt>(
    main: &VoxMain<T>,
    clip_ids: &[U32Id<BVoxClip>],
) -> TreeGrid<TreeGridJsonValueCells> {
    let mut grid = TreeGrid::with_cells(TreeGridJsonValueCells);

    let root_id = grid.retain_root(TreeGridLabel::bare("animations"));

    for &clip_id in clip_ids {
        let clip = main
            .clip(clip_id)
            .expect("the caller's clip ids are the main's");

        let branch_id = grid.retain_child(root_id, TreeGridLabel::bare(clip_id.to_string()));

        for (label, value) in fields(clip) {
            let field_id = grid.retain_child(branch_id, TreeGridLabel::bare(label));

            grid.push_value(field_id, value);
        }
    }

    grid
}

fn fields(clip: &VoxClip) -> [(&'static str, TreeGridJsonValue); 5] {
    let count = |tracks: usize| TreeGridJsonValue::int(tracks as i64);

    [
        ("name", TreeGridJsonValue::new(clip.name.as_str())),
        ("duration", TreeGridJsonValue::float(clip.duration())),
        ("rigid_tracks", count(clip.rigid_tracks.len())),
        ("flipbook_tracks", count(clip.flipbook_tracks.len())),
        ("palette_tracks", count(clip.palette_tracks.len())),
    ]
}

#[cfg(test)]
mod tests {
    use crate::{
        operations::animation::{AnimationListLayout, animation_list},
        test_utilities::animated_main,
        utilities::select_clips,
    };

    fn render(layout: AnimationListLayout) -> String {
        let main = animated_main();

        let clip_ids = select_clips(&main, &[], &[]).unwrap();

        animation_list(&main, &clip_ids, layout)
    }

    #[test]
    fn box_hierarchy_nests_fields_under_each_clip() {
        assert_eq!(
            render(AnimationListLayout::BoxHierarchy),
            "animations\n\
             ├ 0\n\
             │ ├ name: wave\n\
             │ ├ duration: 1\n\
             │ ├ rigid_tracks: 2\n\
             │ ├ flipbook_tracks: 1\n\
             │ └ palette_tracks: 1\n\
             └ 1\n\
             \u{20}\u{20}├ name: idle\n\
             \u{20}\u{20}├ duration: 0\n\
             \u{20}\u{20}├ rigid_tracks: 0\n\
             \u{20}\u{20}├ flipbook_tracks: 0\n\
             \u{20}\u{20}└ palette_tracks: 0\n"
        );
    }

    #[test]
    fn md_tables_list_one_row_per_clip() {
        assert_eq!(
            render(AnimationListLayout::MdTables),
            "# animations\n\
             \n\
             | label | name | duration | rigid_tracks | flipbook_tracks | palette_tracks |\n\
             | ----- | ---- | -------- | ------------ | --------------- | -------------- |\n\
             | 0     | wave | 1        | 2            | 1               | 1              |\n\
             | 1     | idle | 0        | 0            | 0               | 0              |\n"
        );
    }

    #[test]
    fn json_compact_carries_typed_fields() {
        assert_eq!(
            render(AnimationListLayout::JsonCompact),
            "[{\"label\":\"animations\",\"children\":[\
             {\"label\":\"0\",\"children\":[\
             {\"label\":\"name\",\"values\":[\"wave\"]},\
             {\"label\":\"duration\",\"values\":[1]},\
             {\"label\":\"rigid_tracks\",\"values\":[2]},\
             {\"label\":\"flipbook_tracks\",\"values\":[1]},\
             {\"label\":\"palette_tracks\",\"values\":[1]}]},\
             {\"label\":\"1\",\"children\":[\
             {\"label\":\"name\",\"values\":[\"idle\"]},\
             {\"label\":\"duration\",\"values\":[0]},\
             {\"label\":\"rigid_tracks\",\"values\":[0]},\
             {\"label\":\"flipbook_tracks\",\"values\":[0]},\
             {\"label\":\"palette_tracks\",\"values\":[0]}]}]}]\n"
        );
    }
}
