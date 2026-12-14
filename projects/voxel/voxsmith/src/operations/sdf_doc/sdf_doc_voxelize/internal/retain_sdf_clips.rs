use crate::{
    Result,
    operations::sdf_doc::{PlaceNode, rotation_quaternion},
};
use branded_id::U32Id;
use sdfcore::{
    BSdfHierarchyNode, SdfInterpolation, SdfRigidTrack, SdfRigidTrackValues, SdfRotationTrackValue,
    SdfState,
};
use std::{collections::HashMap, f64::consts::PI};
use ty_math::{TyQuaternionF64, TyVector3F64};
use voxcore::{
    BVoxHierarchyNode, VoxClip, VoxFlipbookTrack, VoxInterpolation, VoxMain, VoxRigidTrack,
    VoxRigidTrackValues,
};

/// Adds the clips of `state` to `main`, whose nodes sit on the lattice of
/// cells `voxel_size` across. The node at `node_ids[i]` holds `nodes[i]`, and
/// the flipbook at `flipbook_ids[i]` shows its frames. A track drives every
/// node that holds its part. Errors when `main` rejects a clip.
pub fn retain_sdf_clips(
    main: &mut VoxMain,
    state: &SdfState,
    nodes: &[PlaceNode],
    node_ids: &[U32Id<BVoxHierarchyNode>],
    flipbook_ids: &[Option<U32Id<BVoxHierarchyNode>>],
    voxel_size: f64,
) -> Result<()> {
    let mut part_nodes: HashMap<U32Id<BSdfHierarchyNode>, Vec<usize>> = HashMap::new();

    for (index, node) in nodes.iter().enumerate() {
        part_nodes.entry(node.node_id).or_default().push(index);
    }

    let holding = |node_id: U32Id<BSdfHierarchyNode>| -> &[usize] {
        part_nodes
            .get(&node_id)
            .expect("check_model checked that each track drives a placed part")
    };

    for clip in &state.clips {
        assert!(
            clip.palette_tracks.is_empty(),
            "sampling checked that no clip holds a palette track"
        );

        let mut vox_clip = VoxClip {
            name: clip.name.clone(),
            ..VoxClip::default()
        };

        for track in &clip.rigid_tracks {
            let offset = state.hierarchy_nodes[track.node_id.to_usize_id()].offset;

            for &index in holding(track.node_id) {
                vox_clip.rigid_tracks.push(VoxRigidTrack {
                    node_id: node_ids[index],
                    interpolation: interpolation(track.interpolation),
                    times: track.times.clone(),
                    values: rigid_values(track, &nodes[index], offset, voxel_size),
                });
            }
        }

        for track in &clip.flipbook_tracks {
            for &index in holding(track.node_id) {
                vox_clip.flipbook_tracks.push(VoxFlipbookTrack {
                    node_id: flipbook_ids[index]
                        .expect("check_model checked that a flipbook track drives a flipbook"),
                    times: track.times.clone(),
                    frames: track.frames.clone(),
                });
            }
        }

        main.retain_clip(vox_clip)?;
    }

    Ok(())
}

fn interpolation(interpolation: SdfInterpolation) -> VoxInterpolation {
    match interpolation {
        SdfInterpolation::Step => VoxInterpolation::Step,
        SdfInterpolation::Linear => VoxInterpolation::Linear,
        SdfInterpolation::CubicSpline => VoxInterpolation::CubicSpline,
    }
}

/// The voxj values of `track` on `node`, whose part rests at `offset`.
fn rigid_values(
    track: &SdfRigidTrack,
    node: &PlaceNode,
    offset: TyVector3F64,
    voxel_size: f64,
) -> VoxRigidTrackValues {
    let tangent =
        |index: usize| track.interpolation == SdfInterpolation::CubicSpline && index % 3 != 1;

    match &track.values {
        SdfRigidTrackValues::Offset(offsets) => {
            // A root node sits in meters and every other node in voxels.
            let scale = if node.root { 1.0 } else { voxel_size.recip() };

            VoxRigidTrackValues::Position(
                offsets
                    .iter()
                    .enumerate()
                    .map(|(index, value)| {
                        if tangent(index) {
                            node.above * (*value * scale)
                        } else {
                            node.transform.position + node.above * ((*value - offset) * scale)
                        }
                    })
                    .collect(),
            )
        }

        SdfRigidTrackValues::Rotation(values) => {
            let mut keys: Vec<TyQuaternionF64> = Vec::with_capacity(track.times.len());

            for value in values {
                if let SdfRotationTrackValue::Rotation(rotation) = value {
                    let key = rotation_quaternion(rotation);

                    keys.push(match keys.last() {
                        Some(previous) if previous.dot(key) < 0.0 => -key,
                        _ => key,
                    });
                }
            }

            let per_key = values.len() / keys.len();

            VoxRigidTrackValues::Rotation(
                values
                    .iter()
                    .enumerate()
                    .map(|(index, value)| {
                        let key = keys[index / per_key];

                        match value {
                            SdfRotationTrackValue::Rotation(_) => node.above * key,

                            SdfRotationTrackValue::AngularVelocity(velocity) => {
                                let velocity = TyQuaternionF64::from_xyzw(
                                    velocity.x, velocity.y, velocity.z, 0.0,
                                );

                                node.above * (velocity * key) * (PI / 360.0)
                            }
                        }
                    })
                    .collect(),
            )
        }
    }
}

#[cfg(all(test, feature = "impl"))]
mod tests {
    use crate::{
        dependencies::DependenciesImpl,
        operations::sdf_doc::{
            SdfSampleOptions, at_size, flipbook_main, parts_main, sample, shared_leaf_main,
            to_vox_main,
        },
        utilities::{FillMode, FlattenMode, VoxelFrame},
    };
    use branded_id::U32Id;
    use sdfcore::{
        SdfAxisRotation, SdfClip, SdfFlipbookTrack, SdfHierarchyNodeKind, SdfInterpolation,
        SdfMain, SdfRigidTrack, SdfRigidTrackValues, SdfRotationTrackValue, SdfState,
    };
    use std::f64::consts::PI;
    use ty_math::{TyAxis3, TyVector3F64};
    use voxcore::{VoxMain, VoxRigidTrackValues};

    /// `state` with the node at `node_id` a joint.
    fn joint(mut state: SdfState, node_id: u32) -> SdfState {
        let SdfHierarchyNodeKind::Node { joint, .. } =
            &mut state.hierarchy_nodes[U32Id::from_u32(node_id).to_usize_id()].kind
        else {
            panic!("the part is a plain part");
        };

        *joint = true;

        state
    }

    /// The document of `state` holding the clip `wave` of `rigid_tracks` and
    /// `flipbook_tracks`, sampled at `voxel_size` under the world frame and
    /// `flatten`.
    fn write(
        mut state: SdfState,
        rigid_tracks: Vec<SdfRigidTrack>,
        flipbook_tracks: Vec<SdfFlipbookTrack>,
        voxel_size: f64,
        flatten: FlattenMode,
    ) -> VoxMain {
        state.clips.push(SdfClip {
            name: "wave".to_owned(),
            rigid_tracks,
            flipbook_tracks,
            ..SdfClip::default()
        });

        let main = SdfMain::new(state).unwrap();

        let options = SdfSampleOptions {
            frame: VoxelFrame::World,
            flatten,
            ..at_size(voxel_size)
        };
        let sampling = sample(&DependenciesImpl, &main, &options).unwrap();

        to_vox_main(&main, &sampling, FillMode::Solid).unwrap()
    }

    fn track(
        node_id: u32,
        interpolation: SdfInterpolation,
        times: Vec<f64>,
        values: SdfRigidTrackValues,
    ) -> SdfRigidTrack {
        SdfRigidTrack {
            node_id: U32Id::from_u32(node_id),
            interpolation,
            times,
            values,
        }
    }

    fn about_z(degrees: f64) -> SdfRotationTrackValue {
        SdfRotationTrackValue::Rotation(vec![SdfAxisRotation {
            axis: TyAxis3::Z,
            degrees,
        }])
    }

    /// The name of each node the clip's rigid tracks drive beside the
    /// tracks' values.
    fn rigid_tracks(document: &VoxMain) -> Vec<(String, VoxRigidTrackValues)> {
        let (_, clip) = document.iter_clips().next().unwrap();

        clip.rigid_tracks
            .iter()
            .map(|track| {
                let node = document.hierarchy_node(track.node_id).unwrap();

                (node.name.clone(), track.values.clone())
            })
            .collect()
    }

    /// Asserts that each of `values` lies within rounding of the components
    /// in `expected`.
    fn assert_values(values: &VoxRigidTrackValues, expected: &[&[f64]]) {
        let components: Vec<Vec<f64>> = match values {
            VoxRigidTrackValues::Position(positions) => positions
                .iter()
                .map(|position| position.to_array().to_vec())
                .collect(),

            VoxRigidTrackValues::Rotation(rotations) => rotations
                .iter()
                .map(|rotation| rotation.to_array().to_vec())
                .collect(),

            VoxRigidTrackValues::Scale(_) => panic!("no track scales its node"),
        };

        let close = components.len() == expected.len()
            && components.iter().zip(expected).all(|(value, expected)| {
                value
                    .iter()
                    .zip(expected.iter())
                    .all(|(component, expected)| (component - expected).abs() < 1e-12)
            });

        assert!(close, "{components:?} is not {expected:?}");
    }

    #[test]
    fn an_offset_counts_meters_on_a_root_and_voxels_below_it() {
        let document = write(
            joint(parts_main().into_state(), 0),
            vec![
                track(
                    2,
                    SdfInterpolation::Step,
                    vec![0.0, 1.0],
                    SdfRigidTrackValues::Offset(vec![
                        TyVector3F64::ZERO,
                        TyVector3F64::new(1.0, 0.0, 0.0),
                    ]),
                ),
                track(
                    0,
                    SdfInterpolation::CubicSpline,
                    vec![0.0],
                    SdfRigidTrackValues::Offset(vec![
                        TyVector3F64::new(0.0, 0.0, 2.0),
                        TyVector3F64::new(0.0, 1.0, 0.0),
                        TyVector3F64::new(0.0, 0.0, 2.0),
                    ]),
                ),
            ],
            Vec::new(),
            0.5,
            FlattenMode::None,
        );

        assert_eq!(
            rigid_tracks(&document),
            [
                (
                    "model".to_owned(),
                    VoxRigidTrackValues::Position(vec![
                        TyVector3F64::ZERO,
                        TyVector3F64::new(1.0, 0.0, 0.0),
                    ])
                ),
                (
                    "lid".to_owned(),
                    VoxRigidTrackValues::Position(vec![
                        TyVector3F64::new(0.0, 0.0, 4.0),
                        TyVector3F64::new(4.0, 6.0, 4.0),
                        TyVector3F64::new(0.0, 0.0, 4.0),
                    ])
                ),
            ]
        );
    }

    #[test]
    fn a_turn_becomes_a_quaternion_signed_nearer_the_key_before_it() {
        let document = write(
            joint(parts_main().into_state(), 0),
            vec![track(
                0,
                SdfInterpolation::Linear,
                vec![0.0, 1.0],
                SdfRigidTrackValues::Rotation(vec![about_z(0.0), about_z(270.0)]),
            )],
            Vec::new(),
            1.0,
            FlattenMode::None,
        );

        let half = (PI / 4.0).sin();

        assert_values(
            &rigid_tracks(&document)[0].1,
            &[&[0.0, 0.0, 0.0, 1.0], &[0.0, 0.0, -half, half]],
        );
    }

    #[test]
    fn a_cubic_turn_s_angular_velocity_becomes_its_quaternion_rate() {
        let spin = SdfRotationTrackValue::AngularVelocity(TyVector3F64::new(0.0, 0.0, 240.0));

        let document = write(
            joint(parts_main().into_state(), 0),
            vec![track(
                0,
                SdfInterpolation::CubicSpline,
                vec![0.25],
                SdfRigidTrackValues::Rotation(vec![spin.clone(), about_z(60.0), spin]),
            )],
            Vec::new(),
            1.0,
            FlattenMode::None,
        );

        // Turning at 4 pi / 3 radians per second through 60 degrees, the
        // quaternion changes at 2 pi / 3 times [0, 0, cos 30, -sin 30].
        let rate = [0.0, 0.0, PI / 3.0_f64.sqrt(), -PI / 3.0];

        assert_values(
            &rigid_tracks(&document)[0].1,
            &[&rate, &[0.0, 0.0, 0.5, 3.0_f64.sqrt() / 2.0], &rate],
        );
    }

    #[test]
    fn flattening_adds_the_turns_above_a_joint_into_each_key() {
        let mut state = joint(parts_main().into_state(), 0);

        // The pebble turns a quarter about z and holds the lid.
        let pebble = &mut state.hierarchy_nodes[U32Id::from_u32(1).to_usize_id()];

        pebble.rotation = vec![SdfAxisRotation {
            axis: TyAxis3::Z,
            degrees: 90.0,
        }];

        let SdfHierarchyNodeKind::Node { child_node_ids, .. } = &mut pebble.kind else {
            panic!("the pebble is a plain part");
        };

        child_node_ids.push(U32Id::from_u32(0));

        let SdfHierarchyNodeKind::Node { child_node_ids, .. } =
            &mut state.hierarchy_nodes[U32Id::from_u32(2).to_usize_id()].kind
        else {
            panic!("the model is a plain part");
        };

        *child_node_ids = vec![U32Id::from_u32(1)];

        let document = write(
            state,
            vec![
                track(
                    0,
                    SdfInterpolation::Step,
                    vec![0.0],
                    SdfRigidTrackValues::Offset(vec![TyVector3F64::new(1.0, 0.0, 0.0)]),
                ),
                track(
                    0,
                    SdfInterpolation::Step,
                    vec![0.0],
                    SdfRigidTrackValues::Rotation(vec![about_z(0.0)]),
                ),
            ],
            Vec::new(),
            1.0,
            FlattenMode::Nodes,
        );

        let tracks = rigid_tracks(&document);

        assert_eq!([&tracks[0].0, &tracks[1].0], ["lid", "lid"]);

        // The pebble's quarter turn about [6, 0, 0] carries the lid's pivot to
        // [4, -4, 2] and its move along x onto y.
        assert_values(&tracks[0].1, &[&[4.0, -3.0, 2.0]]);

        let half = (PI / 4.0).sin();

        assert_values(&tracks[1].1, &[&[0.0, 0.0, half, half]]);
    }

    #[test]
    fn a_track_drives_each_node_that_holds_its_part() {
        let document = write(
            joint(shared_leaf_main(2.0).into_state(), 0),
            vec![track(
                0,
                SdfInterpolation::Step,
                vec![0.0],
                SdfRigidTrackValues::Rotation(vec![about_z(0.0)]),
            )],
            Vec::new(),
            1.0,
            FlattenMode::Nodes,
        );

        let names: Vec<String> = rigid_tracks(&document)
            .into_iter()
            .map(|(name, _)| name)
            .collect();

        assert_eq!(names, ["leaf", "leaf"]);
    }

    #[test]
    fn a_flipbook_track_switches_the_flipbook_node() {
        let flipbook_track = || SdfFlipbookTrack {
            node_id: U32Id::from_u32(1),
            times: vec![0.0, 0.5],
            frames: vec![0, 1],
        };

        let switched = |state: SdfState| {
            let document = write(
                state,
                Vec::new(),
                vec![flipbook_track()],
                1.0,
                FlattenMode::None,
            );
            let (_, clip) = document.iter_clips().next().unwrap();
            let track = &clip.flipbook_tracks[0];

            assert_eq!(track.frames, [0, 1]);

            document.hierarchy_node(track.node_id).unwrap().name.clone()
        };

        assert_eq!(switched(flipbook_main().into_state()), "pebble");

        let mut state = flipbook_main().into_state();

        state.hierarchy_nodes[U32Id::from_u32(1).to_usize_id()].pivot =
            TyVector3F64::new(6.5, 0.0, 0.0);

        assert_eq!(switched(state), "voxels");
    }
}
