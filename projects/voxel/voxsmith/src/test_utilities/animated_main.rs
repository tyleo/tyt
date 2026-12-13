use crate::test_utilities::flipbook_id;
use branded_id::U32Id;
use ty_math::{TyQuaternionF64, TyVector3F64, TyVector3U32};
use voxcore::{
    VoxClip, VoxFlipbookTrack, VoxHierarchyNode, VoxInterpolation, VoxMain, VoxObject, VoxPalette,
    VoxPaletteTrack, VoxPaletteTrackValues, VoxRigidTrack, VoxRigidTrackValues, VoxValuePool,
};

/// A main with two clips: `wave` holds every kind of track, and `idle` holds
/// none.
pub fn animated_main() -> VoxMain {
    let mut main = VoxMain::default();

    let arm = VoxHierarchyNode {
        name: "arm".to_owned(),
        ..VoxHierarchyNode::default()
    };

    let arm_id = main.retain_hierarchy_node(arm).unwrap();

    let frame_ids = ["flame-a", "flame-b"]
        .map(|name| {
            let object = VoxObject::new(name.to_owned(), TyVector3U32::ONE).unwrap();

            main.retain_object(object).unwrap()
        })
        .to_vec();

    let flame_id = flipbook_id(&mut main, "flame", frame_ids);

    let value_pool_id = main.retain_value_pool(VoxValuePool::float(vec![1.0]).unwrap());

    let mut palette = VoxPalette::default();

    let property_id = palette
        .retain_property("emissiveStrength".to_owned(), value_pool_id)
        .unwrap();

    let material_id = palette.retain_material(vec![U32Id::from_u32(0)]).unwrap();

    let palette_id = main.retain_palette(palette).unwrap();

    let half_turn = TyQuaternionF64::from_xyzw(0.0, 0.0, 1.0, 0.0);

    main.retain_clip(VoxClip {
        name: "wave".to_owned(),
        rigid_tracks: vec![
            VoxRigidTrack {
                node_id: arm_id,
                interpolation: VoxInterpolation::Linear,
                times: vec![0.0, 0.5],
                values: VoxRigidTrackValues::Rotation(vec![TyQuaternionF64::IDENTITY, half_turn]),
            },
            VoxRigidTrack {
                node_id: arm_id,
                interpolation: VoxInterpolation::Step,
                times: vec![0.0, 0.5],
                values: VoxRigidTrackValues::Position(vec![TyVector3F64::ZERO, TyVector3F64::Y]),
            },
        ],
        flipbook_tracks: vec![VoxFlipbookTrack {
            node_id: flame_id,
            times: vec![0.0, 0.25],
            frames: vec![0, 1],
        }],
        palette_tracks: vec![VoxPaletteTrack {
            palette_id,
            material_id,
            property_id,
            interpolation: VoxInterpolation::CubicSpline,
            times: vec![0.0, 1.0],
            values: VoxPaletteTrackValues::Float(vec![0.0, 1.0, 2.0, -2.0, 4.0, 0.0]),
        }],
    })
    .unwrap();

    main.retain_clip(VoxClip {
        name: "idle".to_owned(),
        ..VoxClip::default()
    })
    .unwrap();

    main
}
