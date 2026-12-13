use crate::{operations::animation::AnimationShowLayout, utilities::vox_value_to_json};
use branded_id::U32Id;
use treegrid::{
    BTreeGridNode, TreeGrid, TreeGridBoxHierarchyOptions, TreeGridJsonValue,
    TreeGridJsonValueCells, TreeGridLabel, TreeGridRenderBoxHierarchy, TreeGridRenderJson,
};
use voxcore::{
    BVoxClip, BVoxHierarchyNode, VoxExt, VoxFlipbookTrack, VoxInterpolation, VoxMain,
    VoxPaletteTrack, VoxPaletteTrackValues, VoxRigidTrack, VoxRigidTrackValues,
};

type Grid = TreeGrid<TreeGridJsonValueCells>;

type GridNodeId = U32Id<BTreeGridNode>;

/// Renders the tracks and keys of each clip in `clip_ids` in `layout`. Every
/// id in `clip_ids` must be one of `main`'s clips.
pub fn animation_show<T: VoxExt>(
    main: &VoxMain<T>,
    clip_ids: &[U32Id<BVoxClip>],
    layout: AnimationShowLayout,
) -> String {
    let grid = build_grid(main, clip_ids);

    match layout {
        AnimationShowLayout::BoxHierarchy => {
            grid.render_box_hierarchy(&TreeGridBoxHierarchyOptions::default().with_bare_roots(true))
        }

        AnimationShowLayout::JsonCompact => grid.render_json_compact(),

        AnimationShowLayout::JsonPretty => grid.render_json_pretty(),
    }
}

fn build_grid<T: VoxExt>(main: &VoxMain<T>, clip_ids: &[U32Id<BVoxClip>]) -> Grid {
    let mut grid = TreeGrid::with_cells(TreeGridJsonValueCells);

    let root_id = grid.retain_root(TreeGridLabel::bare("animations"));

    for &clip_id in clip_ids {
        let clip = main
            .clip(clip_id)
            .expect("the caller's clip ids are the main's");

        let clip_node_id = grid.retain_child(root_id, TreeGridLabel::bare(clip_id.to_string()));

        let name = TreeGridJsonValue::new(clip.name.as_str());

        retain_field(&mut grid, clip_node_id, "name", vec![name]);

        let duration = TreeGridJsonValue::float(clip.duration());

        retain_field(&mut grid, clip_node_id, "duration", vec![duration]);

        let rigid_tracks = &clip.rigid_tracks;

        let list_id = retain_list(&mut grid, clip_node_id, "rigid_tracks", rigid_tracks.len());

        for (index, track) in rigid_tracks.iter().enumerate() {
            retain_rigid_track(&mut grid, main, list_id, index, track);
        }

        let flipbook_tracks = &clip.flipbook_tracks;

        let list_id = retain_list(
            &mut grid,
            clip_node_id,
            "flipbook_tracks",
            flipbook_tracks.len(),
        );

        for (index, track) in flipbook_tracks.iter().enumerate() {
            retain_flipbook_track(&mut grid, main, list_id, index, track);
        }

        let palette_tracks = &clip.palette_tracks;

        let list_id = retain_list(
            &mut grid,
            clip_node_id,
            "palette_tracks",
            palette_tracks.len(),
        );

        for (index, track) in palette_tracks.iter().enumerate() {
            retain_palette_track(&mut grid, main, list_id, index, track);
        }
    }

    grid
}

fn retain_rigid_track<T: VoxExt>(
    grid: &mut Grid,
    main: &VoxMain<T>,
    list_id: GridNodeId,
    index: usize,
    track: &VoxRigidTrack,
) {
    let track_id = grid.retain_child(list_id, TreeGridLabel::bare(index.to_string()));

    retain_node(grid, main, track_id, track.node_id);

    let path = match &track.values {
        VoxRigidTrackValues::Position(_) => "position",
        VoxRigidTrackValues::Rotation(_) => "rotation",
        VoxRigidTrackValues::Scale(_) => "scale",
    };

    retain_field(grid, track_id, "path", vec![TreeGridJsonValue::new(path)]);

    retain_interpolation(grid, track_id, track.interpolation);

    retain_keys(
        grid,
        track_id,
        &track.times,
        track.interpolation,
        |index| match &track.values {
            VoxRigidTrackValues::Position(vectors) | VoxRigidTrackValues::Scale(vectors) => {
                floats(vectors[index].to_array())
            }

            VoxRigidTrackValues::Rotation(rotations) => floats(rotations[index].to_array()),
        },
    );
}

fn retain_flipbook_track<T: VoxExt>(
    grid: &mut Grid,
    main: &VoxMain<T>,
    list_id: GridNodeId,
    index: usize,
    track: &VoxFlipbookTrack,
) {
    let track_id = grid.retain_child(list_id, TreeGridLabel::bare(index.to_string()));

    retain_node(grid, main, track_id, track.node_id);

    retain_keys(
        grid,
        track_id,
        &track.times,
        VoxInterpolation::Step,
        |index| vec![TreeGridJsonValue::int(track.frames[index] as i64)],
    );
}

fn retain_palette_track<T: VoxExt>(
    grid: &mut Grid,
    main: &VoxMain<T>,
    list_id: GridNodeId,
    index: usize,
    track: &VoxPaletteTrack,
) {
    let track_id = grid.retain_child(list_id, TreeGridLabel::bare(index.to_string()));

    let property = main
        .palette(track.palette_id)
        .and_then(|palette| palette.property(track.property_id))
        .expect("a retained clip's targets are live");

    let id = |id: u32| vec![TreeGridJsonValue::int(i64::from(id))];

    retain_field(grid, track_id, "palette", id(track.palette_id.to_u32()));

    retain_field(grid, track_id, "material", id(track.material_id.to_u32()));

    let property_name = TreeGridJsonValue::new(property.name.as_str());

    retain_field(grid, track_id, "property", vec![property_name]);

    retain_interpolation(grid, track_id, track.interpolation);

    retain_keys(grid, track_id, &track.times, track.interpolation, |index| {
        palette_value(&track.values, index)
    });
}

fn retain_node<T: VoxExt>(
    grid: &mut Grid,
    main: &VoxMain<T>,
    track_id: GridNodeId,
    node_id: U32Id<BVoxHierarchyNode>,
) {
    let node = main
        .hierarchy_node(node_id)
        .expect("a retained clip's targets are live");

    let id = TreeGridJsonValue::int(i64::from(node_id.to_u32()));

    retain_field(grid, track_id, "node", vec![id]);

    let name = TreeGridJsonValue::new(node.name.as_str());

    retain_field(grid, track_id, "node_name", vec![name]);
}

/// The interpolation as the Voxel Json file writes it.
fn retain_interpolation(grid: &mut Grid, track_id: GridNodeId, interpolation: VoxInterpolation) {
    let name = match interpolation {
        VoxInterpolation::Step => "STEP",
        VoxInterpolation::Linear => "LINEAR",
        VoxInterpolation::CubicSpline => "CUBICSPLINE",
    };

    retain_field(
        grid,
        track_id,
        "interpolation",
        vec![TreeGridJsonValue::new(name)],
    );
}

/// `value` reads an entry of the track's values by index.
fn retain_keys(
    grid: &mut Grid,
    track_id: GridNodeId,
    times: &[f64],
    interpolation: VoxInterpolation,
    value: impl Fn(usize) -> Vec<TreeGridJsonValue>,
) {
    let keys_id = grid.retain_child(track_id, TreeGridLabel::bare("keys"));

    for (key, time) in times.iter().enumerate() {
        let key_id = grid.retain_child(keys_id, TreeGridLabel::bare(time.to_string()));

        if interpolation != VoxInterpolation::CubicSpline {
            push_values(grid, key_id, value(key));

            continue;
        }

        for (offset, label) in ["in", "value", "out"].into_iter().enumerate() {
            retain_field(grid, key_id, label, value(3 * key + offset));
        }
    }
}

/// A list branch, or a `label: []` leaf when the list is empty.
fn retain_list(grid: &mut Grid, parent_id: GridNodeId, label: &str, len: usize) -> GridNodeId {
    let list_id = grid.retain_child(parent_id, TreeGridLabel::bare(label));

    if len == 0 {
        grid.push_value(list_id, TreeGridJsonValue::new("[]"));
    }

    list_id
}

fn retain_field(
    grid: &mut Grid,
    parent_id: GridNodeId,
    label: &str,
    values: Vec<TreeGridJsonValue>,
) {
    let field_id = grid.retain_child(parent_id, TreeGridLabel::bare(label));

    push_values(grid, field_id, values);
}

fn push_values(grid: &mut Grid, node_id: GridNodeId, values: Vec<TreeGridJsonValue>) {
    for value in values {
        grid.push_value(node_id, value);
    }
}

fn palette_value(values: &VoxPaletteTrackValues, index: usize) -> Vec<TreeGridJsonValue> {
    match values {
        VoxPaletteTrackValues::Bool(flags) => vec![TreeGridJsonValue::bool(flags[index])],

        VoxPaletteTrackValues::Float(numbers) => vec![TreeGridJsonValue::float(numbers[index])],

        VoxPaletteTrackValues::Int(numbers) => vec![TreeGridJsonValue::int(numbers[index])],

        VoxPaletteTrackValues::Json(items) => {
            vec![TreeGridJsonValue::json(vox_value_to_json(&items[index]))]
        }

        VoxPaletteTrackValues::String(texts) => {
            vec![TreeGridJsonValue::new(texts[index].as_str())]
        }

        VoxPaletteTrackValues::Vec2Float(vectors) => floats(vectors[index]),

        VoxPaletteTrackValues::Vec2Int(vectors) => ints(vectors[index]),

        VoxPaletteTrackValues::Vec3Float(vectors) => floats(vectors[index]),

        VoxPaletteTrackValues::Vec3Int(vectors) => ints(vectors[index]),

        VoxPaletteTrackValues::Vec4Float(vectors) => floats(vectors[index]),

        VoxPaletteTrackValues::Vec4Int(vectors) => ints(vectors[index]),
    }
}

fn floats<const N: usize>(components: [f64; N]) -> Vec<TreeGridJsonValue> {
    components.map(TreeGridJsonValue::float).to_vec()
}

fn ints<const N: usize>(components: [i64; N]) -> Vec<TreeGridJsonValue> {
    components.map(TreeGridJsonValue::int).to_vec()
}

#[cfg(test)]
mod tests {
    use crate::{
        operations::animation::{AnimationShowLayout, animation_show},
        test_utilities::animated_main,
        utilities::select_clips,
    };

    fn render(layout: AnimationShowLayout) -> String {
        let main = animated_main();

        let clip_ids = select_clips(&main, &[], &[]).unwrap();

        animation_show(&main, &clip_ids, layout)
    }

    #[test]
    fn box_hierarchy_shows_each_track_and_its_keys() {
        assert_eq!(
            render(AnimationShowLayout::BoxHierarchy),
            "animations\n\
             ├ 0\n\
             │ ├ name: wave\n\
             │ ├ duration: 1\n\
             │ ├ rigid_tracks\n\
             │ │ ├ 0\n\
             │ │ │ ├ node: 0\n\
             │ │ │ ├ node_name: arm\n\
             │ │ │ ├ path: rotation\n\
             │ │ │ ├ interpolation: LINEAR\n\
             │ │ │ └ keys\n\
             │ │ │   ├ 0: 0 0 0 1\n\
             │ │ │   └ 0.5: 0 0 1 0\n\
             │ │ └ 1\n\
             │ │   ├ node: 0\n\
             │ │   ├ node_name: arm\n\
             │ │   ├ path: position\n\
             │ │   ├ interpolation: STEP\n\
             │ │   └ keys\n\
             │ │     ├ 0: 0 0 0\n\
             │ │     └ 0.5: 0 1 0\n\
             │ ├ flipbook_tracks\n\
             │ │ └ 0\n\
             │ │   ├ node: 1\n\
             │ │   ├ node_name: flame\n\
             │ │   └ keys\n\
             │ │     ├ 0: 0\n\
             │ │     └ 0.25: 1\n\
             │ └ palette_tracks\n\
             │   └ 0\n\
             │     ├ palette: 0\n\
             │     ├ material: 0\n\
             │     ├ property: emissiveStrength\n\
             │     ├ interpolation: CUBICSPLINE\n\
             │     └ keys\n\
             │       ├ 0\n\
             │       │ ├ in: 0\n\
             │       │ ├ value: 1\n\
             │       │ └ out: 2\n\
             │       └ 1\n\
             │         ├ in: -2\n\
             │         ├ value: 4\n\
             │         └ out: 0\n\
             └ 1\n\
             \u{20}\u{20}├ name: idle\n\
             \u{20}\u{20}├ duration: 0\n\
             \u{20}\u{20}├ rigid_tracks: []\n\
             \u{20}\u{20}├ flipbook_tracks: []\n\
             \u{20}\u{20}└ palette_tracks: []\n"
        );
    }

    #[test]
    fn json_compact_carries_typed_values() {
        assert_eq!(
            render(AnimationShowLayout::JsonCompact),
            "[{\"label\":\"animations\",\"children\":[{\"label\":\"0\",\"children\":[\
             {\"label\":\"name\",\"values\":[\"wave\"]},\
             {\"label\":\"duration\",\"values\":[1]},\
             {\"label\":\"rigid_tracks\",\"children\":[\
             {\"label\":\"0\",\"children\":[\
             {\"label\":\"node\",\"values\":[0]},\
             {\"label\":\"node_name\",\"values\":[\"arm\"]},\
             {\"label\":\"path\",\"values\":[\"rotation\"]},\
             {\"label\":\"interpolation\",\"values\":[\"LINEAR\"]},\
             {\"label\":\"keys\",\"children\":[\
             {\"label\":\"0\",\"values\":[0,0,0,1]},\
             {\"label\":\"0.5\",\"values\":[0,0,1,0]}]}]},\
             {\"label\":\"1\",\"children\":[\
             {\"label\":\"node\",\"values\":[0]},\
             {\"label\":\"node_name\",\"values\":[\"arm\"]},\
             {\"label\":\"path\",\"values\":[\"position\"]},\
             {\"label\":\"interpolation\",\"values\":[\"STEP\"]},\
             {\"label\":\"keys\",\"children\":[\
             {\"label\":\"0\",\"values\":[0,0,0]},\
             {\"label\":\"0.5\",\"values\":[0,1,0]}]}]}]},\
             {\"label\":\"flipbook_tracks\",\"children\":[\
             {\"label\":\"0\",\"children\":[\
             {\"label\":\"node\",\"values\":[1]},\
             {\"label\":\"node_name\",\"values\":[\"flame\"]},\
             {\"label\":\"keys\",\"children\":[\
             {\"label\":\"0\",\"values\":[0]},\
             {\"label\":\"0.25\",\"values\":[1]}]}]}]},\
             {\"label\":\"palette_tracks\",\"children\":[\
             {\"label\":\"0\",\"children\":[\
             {\"label\":\"palette\",\"values\":[0]},\
             {\"label\":\"material\",\"values\":[0]},\
             {\"label\":\"property\",\"values\":[\"emissiveStrength\"]},\
             {\"label\":\"interpolation\",\"values\":[\"CUBICSPLINE\"]},\
             {\"label\":\"keys\",\"children\":[\
             {\"label\":\"0\",\"children\":[\
             {\"label\":\"in\",\"values\":[0]},\
             {\"label\":\"value\",\"values\":[1]},\
             {\"label\":\"out\",\"values\":[2]}]},\
             {\"label\":\"1\",\"children\":[\
             {\"label\":\"in\",\"values\":[-2]},\
             {\"label\":\"value\",\"values\":[4]},\
             {\"label\":\"out\",\"values\":[0]}]}]}]}]}]},\
             {\"label\":\"1\",\"children\":[\
             {\"label\":\"name\",\"values\":[\"idle\"]},\
             {\"label\":\"duration\",\"values\":[0]},\
             {\"label\":\"rigid_tracks\",\"values\":[\"[]\"]},\
             {\"label\":\"flipbook_tracks\",\"values\":[\"[]\"]},\
             {\"label\":\"palette_tracks\",\"values\":[\"[]\"]}]}]}]\n"
        );
    }
}
