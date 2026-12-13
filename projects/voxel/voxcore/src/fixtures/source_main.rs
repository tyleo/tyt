use crate::{
    BVoxHierarchyNode, BVoxMaterial, BVoxObject, VoxHierarchyNode, VoxHierarchyNodeKind, VoxMain,
    VoxObject, VoxPalette, VoxValuePool, color::lin_srgba_f64_from_srgba_u8, material::BASE_COLOR,
};
use branded_id::{IdRange, U32Id};
use ty_math::{TyHexColor, TyQuaternionF64, TySrgbaU8, TyTransformF64, TyVector3F64, TyVector3U32};

/// A bare main built straight from voxcore: a red-green object and a blue
/// object sharing one `rgba` palette, placed by a hierarchy of a nested group
/// and two roots. This is the cross-format synthesis input.
pub fn source_main() -> VoxMain<()> {
    let mut main = VoxMain::default();

    // One baseColor palette: a transparent placeholder, then red, green, blue.
    let value_pool_id = main.retain_value_pool(
        VoxValuePool::vec_4_float(
            ["#00000000", "#FF0000FF", "#00FF00FF", "#0000FFFF"]
                .iter()
                .map(|hex| {
                    let srgba = TySrgbaU8::parse_hex(hex).expect("a valid hex color");
                    lin_srgba_f64_from_srgba_u8(srgba).into()
                })
                .collect(),
        )
        .unwrap(),
    );
    let mut palette = VoxPalette::default();
    palette
        .retain_property(BASE_COLOR.to_owned(), value_pool_id)
        .unwrap();
    for value_id in IdRange::from_len(4) {
        palette
            .retain_material(vec![value_id])
            .expect("one value id for the one property");
    }
    let palette_id = main.retain_palette(palette).unwrap();
    let material_id = |index: u32| U32Id::<BVoxMaterial>::from_u32(index);

    // Object 0: a red then a green voxel along x.
    let mut wide = VoxObject::new(String::new(), TyVector3U32::new(2, 1, 1))
        .expect("a 2x1x1 grid is within the dense limit");
    wide.retain_layer(palette_id).unwrap();
    for (x, material_index) in [(0u32, 1u32), (1, 2)] {
        let voxel_id = wide
            .voxel_id(TyVector3U32::new(x, 0, 0))
            .expect("a position within the grid");
        wide.retain_voxel(voxel_id, &[material_id(material_index)])
            .expect("one sample for the one layer");
    }
    main.retain_object(wide).unwrap();

    // Object 1: a single blue voxel.
    let mut unit = VoxObject::new(String::new(), TyVector3U32::new(1, 1, 1))
        .expect("a 1x1x1 grid is within the dense limit");
    unit.retain_layer(palette_id).unwrap();
    let voxel_id = unit
        .voxel_id(TyVector3U32::new(0, 0, 0))
        .expect("a position within the grid");
    unit.retain_voxel(voxel_id, &[material_id(3)])
        .expect("one sample for the one layer");
    main.retain_object(unit).unwrap();

    let object_id = |index: u32| U32Id::<BVoxObject>::from_u32(index);
    let node_id = |index: u32| U32Id::<BVoxHierarchyNode>::from_u32(index);
    let placed_at = |x: f64, y: f64, z: f64| {
        TyTransformF64::new(
            TyVector3F64::new(x, y, z),
            TyQuaternionF64::IDENTITY,
            TyVector3F64::ONE,
        )
    };

    // node 0 groups node 1, which places object 0 at +5x; node 2 places
    // object 1 at +3y. Nodes 0 and 2 are the roots.
    main.retain_hierarchy_nodes(vec![
        VoxHierarchyNode {
            name: "group".to_owned(),
            transform: TyTransformF64::default(),
            kind: VoxHierarchyNodeKind::Node {
                child_node_ids: vec![node_id(1)],
                child_object_ids: Vec::new(),
            },
        },
        VoxHierarchyNode {
            name: "wide".to_owned(),
            transform: placed_at(5.0, 0.0, 0.0),
            kind: VoxHierarchyNodeKind::Node {
                child_node_ids: Vec::new(),
                child_object_ids: vec![object_id(0)],
            },
        },
        VoxHierarchyNode {
            name: "unit".to_owned(),
            transform: placed_at(0.0, 3.0, 0.0),
            kind: VoxHierarchyNodeKind::Node {
                child_node_ids: Vec::new(),
                child_object_ids: vec![object_id(1)],
            },
        },
    ])
    .unwrap();
    main.set_root_hierarchy_node_ids(vec![node_id(0), node_id(2)])
        .unwrap();

    main.validate().expect("a well-formed source main");
    main
}
