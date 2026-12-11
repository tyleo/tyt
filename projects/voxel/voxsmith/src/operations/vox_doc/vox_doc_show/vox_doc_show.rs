use crate::{
    operations::vox_doc::{VoxDocShowDocument, VoxDocShowLayout},
    utilities::property_names,
};
use branded_id::U32Id;
use std::num::NonZeroU8;
use treegrid::{
    BTreeGridNode, TreeGrid, TreeGridJsonValue, TreeGridJsonValueCells, TreeGridLabel,
    TreeGridRecordsTableOptions, TreeGridRenderBoxTables, TreeGridRenderJson,
    TreeGridRenderMdTables, TreeGridTableShape, TreeGridTableShapeKind, TreeGridValue,
};
use ty_math::TyVector3U32;
use voxcore::{BVoxObject, VoxExt, VoxMain, VoxObject};

/// The record sections' heading level, beneath the `# {name}` title.
const SECTION_LEVEL: NonZeroU8 = NonZeroU8::new(2).unwrap();

/// Renders the report on what `main` contains, in `layout`: the facts in
/// `document`, then the main's palettes, then the objects in `object_ids`.
/// Every id in `object_ids` must be one of `main`'s objects.
pub fn vox_doc_show<T: VoxExt>(
    main: &VoxMain<T>,
    object_ids: &[U32Id<BVoxObject>],
    document: &VoxDocShowDocument<'_>,
    layout: VoxDocShowLayout,
) -> String {
    match layout {
        VoxDocShowLayout::BoxTables => render_box_tables(main, object_ids, document),

        VoxDocShowLayout::JsonCompact => {
            build_json_grid(main, object_ids, document).render_json_compact()
        }

        VoxDocShowLayout::JsonPretty => {
            build_json_grid(main, object_ids, document).render_json_pretty()
        }

        VoxDocShowLayout::MdTables => render_md_tables(main, object_ids, document),
    }
}

/// The report as a file-name line over three box-glyph record-table
/// sections: document, palettes, objects.
fn render_box_tables<T: VoxExt>(
    main: &VoxMain<T>,
    object_ids: &[U32Id<BVoxObject>],
    document: &VoxDocShowDocument<'_>,
) -> String {
    let tables = build_records_grid(main, object_ids, document)
        .render_box_tables(TreeGridTableShapeKind::Records);
    format!("{}\n\n{tables}", document.name)
}

/// The report as a file-name heading over three record-table sections:
/// document, palettes, objects.
fn render_md_tables<T: VoxExt>(
    main: &VoxMain<T>,
    object_ids: &[U32Id<BVoxObject>],
    document: &VoxDocShowDocument<'_>,
) -> String {
    let tables = build_records_grid(main, object_ids, document).render_md_tables(
        &TreeGridTableShape::Records(
            TreeGridRecordsTableOptions::default().with_level(SECTION_LEVEL),
        ),
    );
    format!("# {}\n\n{tables}", document.name)
}

/// The flat forest the markdown tables render: `document`, `palettes`, and
/// `objects` section roots whose rows bake every cell as one pre-formatted
/// value under its column's label.
fn build_records_grid<T: VoxExt>(
    main: &VoxMain<T>,
    object_ids: &[U32Id<BVoxObject>],
    document: &VoxDocShowDocument<'_>,
) -> TreeGrid {
    let mut grid = TreeGrid::new();

    let document_root_id = grid.retain_root(TreeGridLabel::bare("document"));
    let cells = [
        Some(("format", document.format.to_string())),
        document
            .format_version
            .map(|version| ("format_version", version.to_string())),
        Some(("has_ext", yes_no(document.has_ext).to_string())),
        Some(("has_edit", yes_no(has_edit(main)).to_string())),
    ];
    retain_cells(&mut grid, document_root_id, cells.into_iter().flatten());

    let palettes_root_id = grid.retain_root(TreeGridLabel::bare("palettes"));
    for (palette_id, palette) in main.iter_palettes() {
        let row_id = grid.retain_child(
            palettes_root_id,
            TreeGridLabel::bare(palette_id.to_string()),
        );
        let cells = [
            ("properties", property_names(palette).join(", ")),
            ("materials", palette.material_count().to_string()),
        ];
        retain_cells(&mut grid, row_id, cells);
    }

    let objects_root_id = grid.retain_root(TreeGridLabel::bare("objects"));
    for (object_id, object) in objects(main, object_ids) {
        let row_id = grid.retain_child(objects_root_id, TreeGridLabel::bare(object_id.to_string()));
        let edit = edit_bounds(object).map_or("-".to_string(), dimensions);
        let [x, y, z] = object.origin().to_array();
        let cells = [
            ("name", object.name().to_string()),
            ("bounds", dimensions(content_bounds(object))),
            ("edit_bounds", edit),
            ("origin", format!("{x}, {y}, {z}")),
            ("voxels", object.live_count().to_string()),
            ("layers", object.layer_count().to_string()),
        ];
        retain_cells(&mut grid, row_id, cells);
    }
    grid
}

/// Retains one node per `(label, value)` pair of `cells` under `parent_id`,
/// each bearing its value as one pre-formatted cell.
fn retain_cells<'a>(
    grid: &mut TreeGrid,
    parent_id: U32Id<BTreeGridNode>,
    cells: impl IntoIterator<Item = (&'a str, String)>,
) {
    for (label, value) in cells {
        let node_id = grid.retain_child(parent_id, TreeGridLabel::bare(label));
        grid.push_value(node_id, TreeGridValue::new(value));
    }
}

/// The report tree the JSON layouts render as the shared envelope:
/// `document`, `palettes`, and `objects` roots carrying each field as a
/// typed value under its label.
fn build_json_grid<T: VoxExt>(
    main: &VoxMain<T>,
    object_ids: &[U32Id<BVoxObject>],
    document: &VoxDocShowDocument<'_>,
) -> TreeGrid<TreeGridJsonValueCells> {
    let mut grid = TreeGrid::with_cells(TreeGridJsonValueCells);

    let document_root_id = grid.retain_root(TreeGridLabel::bare("document"));
    retain_field(
        &mut grid,
        document_root_id,
        "format",
        TreeGridJsonValue::new(document.format),
    );
    if let Some(version) = document.format_version {
        retain_field(
            &mut grid,
            document_root_id,
            "format_version",
            TreeGridJsonValue::int(i64::from(version)),
        );
    }
    retain_field(
        &mut grid,
        document_root_id,
        "has_ext",
        TreeGridJsonValue::bool(document.has_ext),
    );
    retain_field(
        &mut grid,
        document_root_id,
        "has_edit",
        TreeGridJsonValue::bool(has_edit(main)),
    );

    let palettes_root_id = grid.retain_root(TreeGridLabel::bare("palettes"));
    for (palette_id, palette) in main.iter_palettes() {
        let branch_id = grid.retain_child(
            palettes_root_id,
            TreeGridLabel::bare(palette_id.to_string()),
        );
        let properties_id = grid.retain_child(branch_id, TreeGridLabel::bare("properties"));
        for name in property_names(palette) {
            grid.retain_child(properties_id, TreeGridLabel::quoted(name.to_owned()));
        }
        retain_field(
            &mut grid,
            branch_id,
            "materials",
            TreeGridJsonValue::int(palette.material_count() as i64),
        );
    }

    let objects_root_id = grid.retain_root(TreeGridLabel::bare("objects"));
    for (object_id, object) in objects(main, object_ids) {
        let branch_id =
            grid.retain_child(objects_root_id, TreeGridLabel::bare(object_id.to_string()));
        retain_field(
            &mut grid,
            branch_id,
            "name",
            TreeGridJsonValue::new(object.name()),
        );
        retain_triple(&mut grid, branch_id, "bounds", content_bounds(object));
        if let Some(edit) = edit_bounds(object) {
            retain_triple(&mut grid, branch_id, "edit_bounds", edit);
        }
        retain_triple(&mut grid, branch_id, "origin", object.origin());
        retain_field(
            &mut grid,
            branch_id,
            "voxels",
            TreeGridJsonValue::int(object.live_count() as i64),
        );
        retain_field(
            &mut grid,
            branch_id,
            "layers",
            TreeGridJsonValue::int(object.layer_count() as i64),
        );
    }
    grid
}

/// Retains a `label` node bearing one typed `value` under `parent_id`.
fn retain_field(
    grid: &mut TreeGrid<TreeGridJsonValueCells>,
    parent_id: U32Id<BTreeGridNode>,
    label: &str,
    value: TreeGridJsonValue,
) {
    let node_id = grid.retain_child(parent_id, TreeGridLabel::bare(label));
    grid.push_value(node_id, value);
}

/// Retains a `label` node whose series is the integer components of `vector`
/// under `parent_id`.
fn retain_triple<T: Into<i64>>(
    grid: &mut TreeGrid<TreeGridJsonValueCells>,
    parent_id: U32Id<BTreeGridNode>,
    label: &str,
    vector: impl Into<[T; 3]>,
) {
    let node_id = grid.retain_child(parent_id, TreeGridLabel::bare(label));
    for component in vector.into() {
        grid.push_value(node_id, TreeGridJsonValue::int(component.into()));
    }
}

/// Each id in `object_ids` paired with its object.
fn objects<'a, T: VoxExt>(
    main: &'a VoxMain<T>,
    object_ids: &'a [U32Id<BVoxObject>],
) -> impl Iterator<Item = (U32Id<BVoxObject>, &'a VoxObject)> + 'a {
    object_ids.iter().map(|&object_id| {
        let object = main
            .object(object_id)
            .expect("the caller's object ids are the main's");

        (object_id, object)
    })
}

/// Whether any object has an [`edit_bounds`] build volume.
fn has_edit<T: VoxExt>(main: &VoxMain<T>) -> bool {
    main.iter_objects()
        .any(|(_, object)| edit_bounds(object).is_some())
}

/// The size of an object's tight live-voxel extent. `(0, 0, 0)` when empty.
fn content_bounds(object: &VoxObject) -> TyVector3U32 {
    object
        .live_extent()
        .map_or(TyVector3U32::ZERO, |(_, size)| size)
}

/// The object's build volume, but only when it has margin: wider than the tight
/// content or offset from the min corner. `None` when it matches the content.
fn edit_bounds(object: &VoxObject) -> Option<TyVector3U32> {
    let build = object.bounds();
    let has_margin = match object.live_extent() {
        // Off the min corner or short of the build volume on any axis.
        Some((min, size)) => min != TyVector3U32::ZERO || size != build,

        // No live voxels: a non-empty build volume is all margin.
        None => build != TyVector3U32::ZERO,
    };
    has_margin.then_some(build)
}

/// `XxYxZ` for a size.
fn dimensions(size: TyVector3U32) -> String {
    format!("{}x{}x{}", size.x, size.y, size.z)
}

/// `yes` or `no` for a flag.
fn yes_no(flag: bool) -> &'static str {
    if flag { "yes" } else { "no" }
}

#[cfg(test)]
mod tests {
    use crate::operations::vox_doc::{VoxDocShowDocument, VoxDocShowLayout, vox_doc_show};
    use branded_id::U32Id;
    use ty_math::TyVector3U32;
    use voxcore::{BVoxObject, VoxMain, VoxObject, VoxPalette, VoxValuePool};

    /// Every object of `main`, in listing order.
    fn all_object_ids(main: &VoxMain) -> Vec<U32Id<BVoxObject>> {
        main.iter_objects()
            .map(|(object_id, _)| object_id)
            .collect()
    }

    /// Renders every object of `main` in `layout`.
    fn vox_doc_show_all(
        main: &VoxMain,
        document: &VoxDocShowDocument<'_>,
        layout: VoxDocShowLayout,
    ) -> String {
        vox_doc_show(main, &all_object_ids(main), document, layout)
    }

    /// One `baseColor` palette and one tight 1x1x1 object sampling its one
    /// material.
    fn tight_main() -> VoxMain {
        let mut main: VoxMain = VoxMain::default();
        let colors_value_pool_id =
            main.retain_value_pool(VoxValuePool::vec_4_float(vec![[1.0, 0.0, 0.0, 1.0]]).unwrap());
        let mut palette = VoxPalette::default();
        palette
            .retain_property("baseColor".to_owned(), colors_value_pool_id)
            .unwrap();
        let material_id = palette.retain_material(vec![U32Id::from_u32(0)]).unwrap();
        let palette_id = main.retain_palette(palette).unwrap();

        let mut object = VoxObject::new("body".to_owned(), TyVector3U32::new(1, 1, 1)).unwrap();
        object.retain_layer(palette_id).unwrap();
        let voxel_id = object.voxel_id(TyVector3U32::new(0, 0, 0)).unwrap();
        object.retain_voxel(voxel_id, &[material_id]).unwrap();
        main.retain_object(object).unwrap();
        main
    }

    /// A Voxel Json source at `format_version`, carrying no ext block.
    fn voxj_document(name: &str, format_version: u32) -> VoxDocShowDocument<'_> {
        VoxDocShowDocument {
            name,
            format: "voxj",
            format_version: Some(format_version),
            has_ext: false,
        }
    }

    #[test]
    fn box_tables_line_the_sections_with_box_glyphs() {
        let output = vox_doc_show_all(
            &tight_main(),
            &voxj_document("test.voxj", 2),
            VoxDocShowLayout::BoxTables,
        );
        assert!(
            output.starts_with(
                "test.voxj\n\n\
                 document\n\n\
                 ┌────────────────┬───────┐\n\
                 │ label          │ value │\n\
                 ├────────────────┼───────┤\n\
                 │ format         │ voxj  │\n\
                 ├────────────────┼───────┤\n\
                 │ format_version │ 2     │\n\
                 ├────────────────┼───────┤\n\
                 │ has_ext        │ no    │\n\
                 ├────────────────┼───────┤\n\
                 │ has_edit       │ no    │\n\
                 └────────────────┴───────┘\n\
                 \npalettes\n\n\
                 ┌"
            ),
            "{output}"
        );
    }

    #[test]
    fn tables_lists_document_palette_and_object_sections() {
        let output = vox_doc_show_all(
            &tight_main(),
            &voxj_document("test.voxj", 2),
            VoxDocShowLayout::MdTables,
        );
        assert_eq!(
            output,
            "# test.voxj\n\n\
             ## document\n\n\
             | label          | value |\n\
             | -------------- | ----- |\n\
             | format         | voxj  |\n\
             | format_version | 2     |\n\
             | has_ext        | no    |\n\
             | has_edit       | no    |\n\
             \n## palettes\n\n\
             | label | properties | materials |\n\
             | ----- | ---------- | --------- |\n\
             | 0     | baseColor  | 1         |\n\
             \n## objects\n\n\
             | label | name | bounds | edit_bounds | origin  | voxels | layers |\n\
             | ----- | ---- | ------ | ----------- | ------- | ------ | ------ |\n\
             | 0     | body | 1x1x1  | -           | 0, 0, 0 | 1      | 1      |\n"
        );
    }

    #[test]
    fn json_compact_nests_the_envelope_fields_under_each_section() {
        let output = vox_doc_show_all(
            &tight_main(),
            &voxj_document("test.voxj", 2),
            VoxDocShowLayout::JsonCompact,
        );
        assert_eq!(
            output,
            "[{\"label\":\"document\",\"children\":[\
             {\"label\":\"format\",\"values\":[\"voxj\"]},\
             {\"label\":\"format_version\",\"values\":[2]},\
             {\"label\":\"has_ext\",\"values\":[false]},\
             {\"label\":\"has_edit\",\"values\":[false]}]},\
             {\"label\":\"palettes\",\"children\":[{\"label\":\"0\",\"children\":[\
             {\"label\":\"properties\",\"children\":[{\"label\":\"baseColor\"}]},\
             {\"label\":\"materials\",\"values\":[1]}]}]},\
             {\"label\":\"objects\",\"children\":[{\"label\":\"0\",\"children\":[\
             {\"label\":\"name\",\"values\":[\"body\"]},\
             {\"label\":\"bounds\",\"values\":[1,1,1]},\
             {\"label\":\"origin\",\"values\":[0,0,0]},\
             {\"label\":\"voxels\",\"values\":[1]},\
             {\"label\":\"layers\",\"values\":[1]}]}]}]\n"
        );
    }

    #[test]
    fn omits_format_version_without_one() {
        let document = VoxDocShowDocument {
            name: "model.mvox",
            format: "mvox",
            format_version: None,
            has_ext: false,
        };
        let tables = vox_doc_show_all(&tight_main(), &document, VoxDocShowLayout::MdTables);
        assert!(tables.contains("| format   | mvox  |\n"));
        assert!(!tables.contains("format_version"));

        let json = vox_doc_show_all(&tight_main(), &document, VoxDocShowLayout::JsonCompact);
        assert!(!json.contains("format_version"));
    }

    #[test]
    fn reports_edit_bounds_when_an_object_carries_margin() {
        // 3x1x1 build volume, one voxel off the min corner: 1x1x1 content with
        // margin.
        let mut main: VoxMain = VoxMain::default();
        let mut object = VoxObject::new("margin".to_owned(), TyVector3U32::new(3, 1, 1)).unwrap();
        let voxel_id = object.voxel_id(TyVector3U32::new(1, 0, 0)).unwrap();
        object.retain_voxel(voxel_id, &[]).unwrap();
        main.retain_object(object).unwrap();

        let document = voxj_document("sample.voxj", 1);
        let tables = vox_doc_show_all(&main, &document, VoxDocShowLayout::MdTables);
        assert!(tables.contains("| has_edit       | yes   |\n"));
        // Content 1x1x1, edit build volume 3x1x1, origin spaced.
        assert!(
            tables.contains(
                "| 0     | margin | 1x1x1  | 3x1x1       | 0, 0, 0 | 1      | 0      |\n"
            )
        );

        let json = vox_doc_show_all(&main, &document, VoxDocShowLayout::JsonCompact);
        assert!(json.contains("{\"label\":\"has_edit\",\"values\":[true]}"));
        assert!(json.contains(
            "{\"label\":\"bounds\",\"values\":[1,1,1]},\
             {\"label\":\"edit_bounds\",\"values\":[3,1,1]}"
        ));
    }

    #[test]
    fn a_selection_narrows_the_objects_section_and_keeps_document_labels() {
        let mut main = tight_main();
        let object = VoxObject::new("second".to_owned(), TyVector3U32::new(2, 1, 1)).unwrap();
        let second_id = main.retain_object(object).unwrap();

        let document = voxj_document("test.voxj", 2);
        let tables = vox_doc_show(&main, &[second_id], &document, VoxDocShowLayout::MdTables);

        // Only the selected object appears, under its document index. The
        // palettes section stays whole.
        assert!(tables.contains("| 0     | baseColor  | 1         |\n"));
        assert!(!tables.contains("| 0     | body"));
        assert!(tables.contains("| 1     | second | 0x0x0  | 2x1x1"));

        let json = vox_doc_show(
            &main,
            &[second_id],
            &document,
            VoxDocShowLayout::JsonCompact,
        );
        assert!(json.contains(
            "{\"label\":\"objects\",\"children\":[{\"label\":\"1\",\"children\":[\
             {\"label\":\"name\",\"values\":[\"second\"]}"
        ));
    }
}
