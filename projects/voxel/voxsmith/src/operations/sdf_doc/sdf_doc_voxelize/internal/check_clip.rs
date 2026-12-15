use crate::operations::sdf_doc::{
    ArgumentCheck, EntryPaths, SdfMaterialProperties, SdfPlace, base_shades, palette_track_values,
    shade_track_values,
};
use branded_id::IdSlice;
use sdfcore::{
    BSdfMaterial, SdfClip, SdfEntryId, SdfHierarchyNodeKind, SdfInterpolation, SdfMaterial,
    SdfRigidTrackValues, SdfState,
};
use std::{
    collections::{HashMap, HashSet},
    result::Result as StdResult,
};

/// Checks what each track of `clip` drives and its keys. An error points to a
/// part by its first place in `places`, and to a material by its path in
/// `paths`.
pub fn check_clip(
    state: &SdfState,
    places: &[SdfPlace],
    paths: &EntryPaths,
    materials: &IdSlice<BSdfMaterial, SdfMaterialProperties>,
    clip: &SdfClip,
) -> StdResult<(), String> {
    let mut part_paths = HashMap::with_capacity(places.len());

    for place in places {
        part_paths
            .entry(place.node_id)
            .or_insert_with(|| place.path.join("/"));
    }

    let mut rigid_targets = HashSet::with_capacity(clip.rigid_tracks.len());

    for track in &clip.rigid_tracks {
        let node = &state.hierarchy_nodes[track.node_id.to_usize_id()];

        let (path, value_count) = match &track.values {
            SdfRigidTrackValues::Offset(offsets) => ("offset", offsets.len()),
            SdfRigidTrackValues::Rotation(values) => ("rotation", values.len()),
        };

        let Some(part_path) = part_paths.get(&track.node_id) else {
            return Err(unplaced("rigidTrack", &node.name));
        };

        let call = format!("rigidTrack {part_path} {path}");
        let check = ArgumentCheck::new(&call);

        check.expect(
            state.root_hierarchy_node_ids.contains(&track.node_id) || node.joint(),
            "part",
            "a root part, a flipbook, or a joint",
            "a plain part",
        )?;

        if !rigid_targets.insert((track.node_id, path)) {
            return Err(repeated(&call));
        }

        check_keys(
            &check,
            &track.times,
            track.interpolation,
            "values",
            value_count,
        )?;
    }

    let mut flipbook_targets = HashSet::with_capacity(clip.flipbook_tracks.len());

    for track in &clip.flipbook_tracks {
        let node = &state.hierarchy_nodes[track.node_id.to_usize_id()];

        let Some(part_path) = part_paths.get(&track.node_id) else {
            return Err(unplaced("flipbookTrack", &node.name));
        };

        let call = format!("flipbookTrack {part_path}");
        let check = ArgumentCheck::new(&call);

        let SdfHierarchyNodeKind::Flipbook { frame_ids, .. } = &node.kind else {
            return Err(check.fail("flipbook", "a part from flipbook", "a plain part"));
        };

        if !flipbook_targets.insert(track.node_id) {
            return Err(repeated(&call));
        }

        check_keys(
            &check,
            &track.times,
            SdfInterpolation::Step,
            "frames",
            track.frames.len(),
        )?;

        for (key, &frame) in track.frames.iter().enumerate() {
            check.expect(
                frame < frame_ids.len(),
                &format!("frames[{key}]"),
                &format!("a frame below {}", frame_ids.len()),
                frame,
            )?;
        }
    }

    let mut palette_targets = HashSet::with_capacity(clip.palette_tracks.len());

    for track in &clip.palette_tracks {
        let call = format!(
            "paletteTrack {:?} on {}",
            track.property,
            paths.of(SdfEntryId::Material(track.material_id))
        );
        let check = ArgumentCheck::new(&call);

        check.expect(
            !matches!(
                state.materials[track.material_id.to_usize_id()],
                SdfMaterial::Shade { .. }
            ),
            "material",
            "a base material",
            "a shade, which follows its base",
        )?;

        if !palette_targets.insert((track.material_id, track.property.as_str())) {
            return Err(repeated(&call));
        }

        check_keys(
            &check,
            &track.times,
            track.interpolation,
            "values",
            track.values.len(),
        )?;

        if !paths.reaches(SdfEntryId::Material(track.material_id)) {
            return Err(format!("{call} drives a material the model never paints"));
        }

        let values = palette_track_values(&check, track, materials)?;
        let base = &materials[track.material_id.to_usize_id()];

        for (_, shades, shade_index) in base_shades(state, track.material_id) {
            if track.property == shades.color {
                check.expect(
                    track.interpolation != SdfInterpolation::CubicSpline,
                    "interpolation",
                    "STEP or LINEAR over a color shades step",
                    "CUBICSPLINE",
                )?;
            }

            shade_track_values(
                &track.property,
                track.interpolation,
                &values,
                base,
                shades,
                shade_index,
            )
            .map_err(|message| format!("{call} {message}"))?;
        }
    }

    Ok(())
}

/// Errors unless `times` start at 0 or later and rise, and `value_count`
/// entries of `values` go with them under `interpolation`.
fn check_keys(
    check: &ArgumentCheck,
    times: &[f64],
    interpolation: SdfInterpolation,
    values: &str,
    value_count: usize,
) -> StdResult<(), String> {
    let first = *times.first().expect("sdfcore checks a track holds a key");

    check.at_least_zero("times[0]", first)?;

    for (key, pair) in times.windows(2).enumerate() {
        check.expect(
            pair[1] > pair[0],
            &format!("times[{}]", key + 1),
            &format!("more than {}", pair[0]),
            pair[1],
        )?;
    }

    let (per_time, each) = match interpolation {
        SdfInterpolation::CubicSpline => (3, "three"),
        SdfInterpolation::Linear | SdfInterpolation::Step => (1, "one"),
    };

    check.expect(
        value_count == per_time * times.len(),
        values,
        &format!("{} entries, {each} per time", per_time * times.len()),
        value_count,
    )
}

/// The error for a `call` track on the part `name`, which the model never
/// places.
fn unplaced(call: &str, name: &str) -> String {
    format!("{call} {name} drives a part the model never places")
}

/// The error for a track at `call` that drives what an earlier track drives.
fn repeated(call: &str) -> String {
    format!("{call} drives what an earlier track of the clip drives")
}

#[cfg(test)]
mod tests {
    use crate::operations::sdf_doc::{check_model, flipbook_main};
    use branded_id::U32Id;
    use sdfcore::{
        SdfClip, SdfFlipbookTrack, SdfHierarchyNode, SdfHierarchyNodeKind, SdfInterpolation,
        SdfMain, SdfMaterial, SdfPaletteTrack, SdfPaletteTrackValue, SdfRigidTrack,
        SdfRigidTrackValues, SdfRotationTrackValue, SdfShades, SdfState,
    };
    use std::num::NonZeroU32;
    use ty_math::TyVector3F64;

    /// [`flipbook_main`] with the `lid` a joint, a joint `stray` outside every
    /// root, a shade of the body's material, and `clip`.
    fn state_with(clip: SdfClip) -> SdfState {
        let mut state = flipbook_main().into_state();

        let SdfHierarchyNodeKind::Node { joint, .. } =
            &mut state.hierarchy_nodes[U32Id::from_u32(0).to_usize_id()].kind
        else {
            panic!("the lid is a plain part");
        };

        *joint = true;

        state.hierarchy_nodes.push(SdfHierarchyNode {
            name: "stray".to_owned(),
            pivot: TyVector3F64::ZERO,
            offset: TyVector3F64::ZERO,
            rotation: Vec::new(),
            kind: SdfHierarchyNodeKind::Node {
                joint: true,
                child_object_ids: Vec::new(),
                child_node_ids: Vec::new(),
            },
        });

        state.shades.push(SdfShades {
            base_id: U32Id::from_u32(0),
            color: "baseColor".to_owned(),
            count: NonZeroU32::new(3).unwrap(),
            spread: 0.05,
        });

        state.materials.push(SdfMaterial::Shade {
            shades_id: U32Id::from_u32(0),
            index: 0,
        });

        state.clips.push(clip);

        state
    }

    /// A track on the `rotation` of the node at `node_id` under
    /// `interpolation`, with a key at each of `times`.
    fn turn(node_id: u32, interpolation: SdfInterpolation, times: Vec<f64>) -> SdfRigidTrack {
        let keys = match interpolation {
            SdfInterpolation::CubicSpline => 3 * times.len(),
            SdfInterpolation::Linear | SdfInterpolation::Step => times.len(),
        };

        SdfRigidTrack {
            node_id: U32Id::from_u32(node_id),
            interpolation,
            times,
            values: SdfRigidTrackValues::Rotation(
                (0..keys)
                    .map(|value| match interpolation {
                        SdfInterpolation::CubicSpline if value % 3 != 1 => {
                            SdfRotationTrackValue::AngularVelocity(TyVector3F64::ZERO)
                        }

                        _ => SdfRotationTrackValue::Rotation(Vec::new()),
                    })
                    .collect(),
            ),
        }
    }

    /// A clip with a track of each kind.
    fn wave() -> SdfClip {
        SdfClip {
            name: "wave".to_owned(),
            rigid_tracks: vec![
                turn(0, SdfInterpolation::CubicSpline, vec![0.0, 0.5]),
                SdfRigidTrack {
                    node_id: U32Id::from_u32(2),
                    interpolation: SdfInterpolation::Step,
                    times: vec![0.25],
                    values: SdfRigidTrackValues::Offset(vec![TyVector3F64::ZERO]),
                },
            ],
            flipbook_tracks: vec![SdfFlipbookTrack {
                node_id: U32Id::from_u32(1),
                times: vec![0.0, 2.0],
                frames: vec![0, 1],
            }],
            palette_tracks: vec![SdfPaletteTrack {
                material_id: U32Id::from_u32(0),
                property: "roughness".to_owned(),
                interpolation: SdfInterpolation::Linear,
                times: vec![0.0, 1.0],
                values: vec![
                    SdfPaletteTrackValue::Int(1),
                    SdfPaletteTrackValue::Float(0.5),
                ],
            }],
        }
    }

    /// The error of checking the model that holds `clip`.
    fn error(clip: SdfClip) -> String {
        check_model(&SdfMain::new(state_with(clip)).unwrap())
            .unwrap_err()
            .to_string()
    }

    #[test]
    fn a_clip_following_the_rules_checks() {
        check_model(&SdfMain::new(state_with(wave())).unwrap()).unwrap();
    }

    #[test]
    fn a_track_drives_a_target_of_its_kind() {
        let mut clip = wave();

        clip.rigid_tracks[0].node_id = U32Id::from_u32(1);
        check_model(&SdfMain::new(state_with(clip)).unwrap()).unwrap();

        let mut state = state_with(wave());

        let SdfHierarchyNodeKind::Node { joint, .. } =
            &mut state.hierarchy_nodes[U32Id::from_u32(0).to_usize_id()].kind
        else {
            panic!("the lid is a plain part");
        };

        *joint = false;

        assert_eq!(
            check_model(&SdfMain::new(state).unwrap())
                .unwrap_err()
                .to_string(),
            "clip \"wave\": rigidTrack model/lid rotation part must be a root part, a flipbook, or \
             a joint, not a plain part"
        );

        let mut clip = wave();

        clip.flipbook_tracks[0].node_id = U32Id::from_u32(0);

        assert_eq!(
            error(clip),
            "clip \"wave\": flipbookTrack model/lid flipbook must be a part from flipbook, not a \
             plain part"
        );

        let mut clip = wave();

        clip.palette_tracks[0].material_id = U32Id::from_u32(3);

        assert_eq!(
            error(clip),
            "clip \"wave\": paletteTrack \"roughness\" on materials[3] material must be a base \
             material, not a shade, which follows its base"
        );
    }

    #[test]
    fn a_track_drives_a_part_the_model_places() {
        let mut clip = wave();

        clip.rigid_tracks[0].node_id = U32Id::from_u32(3);

        assert_eq!(
            error(clip),
            "clip \"wave\": rigidTrack stray drives a part the model never places"
        );
    }

    #[test]
    fn each_track_of_a_clip_drives_its_own_target() {
        let mut clip = wave();

        clip.rigid_tracks
            .push(turn(0, SdfInterpolation::Step, vec![0.0]));

        assert_eq!(
            error(clip),
            "clip \"wave\": rigidTrack model/lid rotation drives what an earlier track of the \
             clip drives"
        );

        let mut clip = wave();
        let mut track = clip.palette_tracks[0].clone();

        track.property = "metallic".to_owned();
        clip.palette_tracks.push(track.clone());
        check_model(&SdfMain::new(state_with(clip.clone())).unwrap()).unwrap();

        track.property = "roughness".to_owned();
        clip.palette_tracks.push(track);

        assert_eq!(
            error(clip),
            "clip \"wave\": paletteTrack \"roughness\" on model/body drives what an earlier \
             track of the clip drives"
        );
    }

    #[test]
    fn a_track_s_times_start_at_zero_or_later_and_rise() {
        for (times, message) in [
            (vec![-0.5], "times[0] must be zero or more, not -0.5"),
            (
                vec![0.0, 0.5, 0.5],
                "times[2] must be more than 0.5, not 0.5",
            ),
        ] {
            let mut clip = wave();

            clip.rigid_tracks[0] = turn(0, SdfInterpolation::Linear, times);

            assert_eq!(
                error(clip),
                format!("clip \"wave\": rigidTrack model/lid rotation {message}")
            );
        }
    }

    #[test]
    fn a_track_holds_an_entry_per_key_or_three_per_cubic_key() {
        let mut clip = wave();
        let SdfRigidTrackValues::Rotation(values) = &mut clip.rigid_tracks[0].values else {
            panic!("the first track turns the lid");
        };

        values.pop();

        assert_eq!(
            error(clip),
            "clip \"wave\": rigidTrack model/lid rotation values must be 6 entries, three per \
             time, not 5"
        );

        let mut clip = wave();

        clip.flipbook_tracks[0].frames.pop();

        assert_eq!(
            error(clip),
            "clip \"wave\": flipbookTrack model/pebble frames must be 2 entries, one per time, \
             not 1"
        );
    }

    #[test]
    fn a_flipbook_track_shows_a_frame_of_its_flipbook() {
        let mut clip = wave();

        clip.flipbook_tracks[0].frames[1] = 2;

        assert_eq!(
            error(clip),
            "clip \"wave\": flipbookTrack model/pebble frames[1] must be a frame below 2, not 2"
        );
    }

    #[test]
    fn a_palette_track_drives_a_material_the_model_paints() {
        let mut clip = wave();

        clip.palette_tracks[0].material_id = U32Id::from_u32(4);

        let mut state = state_with(clip);

        state.materials.push(SdfMaterial::Material {
            properties: Vec::new(),
        });

        assert_eq!(
            check_model(&SdfMain::new(state).unwrap())
                .unwrap_err()
                .to_string(),
            "clip \"wave\": paletteTrack \"roughness\" on materials[4] drives a material the \
             model never paints"
        );
    }

    #[test]
    fn a_palette_track_s_values_take_its_property_s_form() {
        let mut clip = wave();

        clip.palette_tracks[0].values[1] = SdfPaletteTrackValue::Float(1.5);

        assert_eq!(
            error(clip),
            "clip \"wave\": paletteTrack \"roughness\" on model/body values[1] must be a \
             number from 0 to 1, not 1.5"
        );
    }

    #[test]
    fn a_track_over_a_shaded_color_steps_or_blends_linearly_to_colors_shades_can_step() {
        let color = |channels: [f64; 3]| {
            SdfPaletteTrackValue::Array(
                channels
                    .into_iter()
                    .chain([1.0])
                    .map(SdfPaletteTrackValue::Float)
                    .collect(),
            )
        };
        let tangent = || SdfPaletteTrackValue::Array(vec![SdfPaletteTrackValue::Int(0); 4]);

        let base_color = |interpolation, values| SdfPaletteTrack {
            material_id: U32Id::from_u32(0),
            property: "baseColor".to_owned(),
            interpolation,
            times: vec![0.0, 1.0],
            values,
        };

        let mut clip = wave();

        clip.palette_tracks[0] = base_color(
            SdfInterpolation::CubicSpline,
            vec![
                tangent(),
                color([0.2, 0.4, 0.6]),
                tangent(),
                tangent(),
                color([0.4, 0.6, 0.8]),
                tangent(),
            ],
        );

        assert_eq!(
            error(clip),
            "clip \"wave\": paletteTrack \"baseColor\" on model/body interpolation must be STEP \
             or LINEAR over a color shades step, not CUBICSPLINE"
        );

        let mut clip = wave();

        clip.palette_tracks[0] = base_color(
            SdfInterpolation::Linear,
            vec![color([0.2, 0.4, 0.6]), color([0.4, 0.6, 0.8])],
        );
        check_model(&SdfMain::new(state_with(clip.clone())).unwrap()).unwrap();

        clip.palette_tracks[0].values[1] = color([0.0; 3]);

        let message = error(clip);

        assert!(
            message.starts_with(
                "clip \"wave\": paletteTrack \"baseColor\" on model/body values[1]: shades \
                 shade 0 must be between black and white"
            ),
            "{message}"
        );
    }
}
