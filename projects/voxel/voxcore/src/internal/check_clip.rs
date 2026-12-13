use crate::{
    Error, Result, VoxClip, VoxFlipbookTrack, VoxHierarchyNodeKind, VoxInterpolation,
    VoxPaletteTrack, VoxPaletteTrackValues, VoxRigidTrack, VoxRigidTrackValues, VoxState,
    VoxTrackIndex, VoxValuePoolValues, floats_in_domain, int_in_domain, ints_in_domain,
};
use std::{collections::HashSet, mem};
use ty_math::{TyQuaternionExt, UNIT_ROTATION_TOLERANCE};

/// The checks [`VoxMain::retain_clip`](crate::VoxMain::retain_clip) makes.
pub fn check_clip(state: &VoxState, clip: &VoxClip) -> Result<()> {
    let mut rigid_targets = HashSet::new();

    for (index, track) in clip.rigid_tracks.iter().enumerate() {
        let track_index = VoxTrackIndex::Rigid(index);
        check_rigid_track(state, track_index, track)?;

        if !rigid_targets.insert((track.node_id, mem::discriminant(&track.values))) {
            return Err(Error::DuplicateTrackTarget { track: track_index });
        }
    }

    let mut flipbook_targets = HashSet::new();

    for (index, track) in clip.flipbook_tracks.iter().enumerate() {
        let track_index = VoxTrackIndex::Flipbook(index);
        check_flipbook_track(state, track_index, track)?;

        if !flipbook_targets.insert(track.node_id) {
            return Err(Error::DuplicateTrackTarget { track: track_index });
        }
    }

    let mut palette_targets = HashSet::new();

    for (index, track) in clip.palette_tracks.iter().enumerate() {
        let track_index = VoxTrackIndex::Palette(index);
        check_palette_track(state, track_index, track)?;

        if !palette_targets.insert((track.palette_id, track.material_id, track.property_id)) {
            return Err(Error::DuplicateTrackTarget { track: track_index });
        }
    }

    Ok(())
}

/// Rigid values follow the node transform rules, except that a cubic spline's
/// tangents need only be finite.
fn check_rigid_track(
    state: &VoxState,
    track_index: VoxTrackIndex,
    track: &VoxRigidTrack,
) -> Result<()> {
    if state.hierarchy_node(track.node_id).is_none() {
        return Err(Error::TrackNode {
            track: track_index,
            node_id: track.node_id,
        });
    }

    check_times(track_index, &track.times)?;

    let interpolation = track.interpolation;

    let bad_value = match &track.values {
        VoxRigidTrackValues::Position(positions) => {
            check_value_count(track_index, positions.len(), &track.times, interpolation)?;
            first_bad(positions, |_, position| !position.is_finite())
        }

        VoxRigidTrackValues::Rotation(rotations) => {
            check_value_count(track_index, rotations.len(), &track.times, interpolation)?;

            first_bad(rotations, |index, rotation| {
                if is_key_value(interpolation, index) {
                    !rotation.is_normalized_within(UNIT_ROTATION_TOLERANCE)
                } else {
                    !rotation.is_finite()
                }
            })
        }

        VoxRigidTrackValues::Scale(scales) => {
            check_value_count(track_index, scales.len(), &track.times, interpolation)?;

            first_bad(scales, |index, scale| {
                let zero = scale.x == 0.0 || scale.y == 0.0 || scale.z == 0.0;
                !scale.is_finite() || (is_key_value(interpolation, index) && zero)
            })
        }
    };

    match bad_value {
        Some(value) => Err(Error::TrackValue {
            track: track_index,
            value,
        }),

        None => Ok(()),
    }
}

fn check_flipbook_track(
    state: &VoxState,
    track_index: VoxTrackIndex,
    track: &VoxFlipbookTrack,
) -> Result<()> {
    let Some(node) = state.hierarchy_node(track.node_id) else {
        return Err(Error::TrackNode {
            track: track_index,
            node_id: track.node_id,
        });
    };

    let VoxHierarchyNodeKind::Flipbook { frame_ids, .. } = &node.kind else {
        return Err(Error::FlipbookTrackNode {
            track: track_index,
            node_id: track.node_id,
        });
    };

    check_times(track_index, &track.times)?;

    check_value_count(
        track_index,
        track.frames.len(),
        &track.times,
        VoxInterpolation::Step,
    )?;

    if let Some((key, &frame)) = track
        .frames
        .iter()
        .enumerate()
        .find(|&(_, &frame)| frame >= frame_ids.len())
    {
        return Err(Error::TrackFrame {
            track: track_index,
            key,
            frame,
            frame_count: frame_ids.len(),
        });
    }

    Ok(())
}

fn check_palette_track(
    state: &VoxState,
    track_index: VoxTrackIndex,
    track: &VoxPaletteTrack,
) -> Result<()> {
    let Some(palette) = state.palette(track.palette_id) else {
        return Err(Error::TrackPalette {
            track: track_index,
            palette_id: track.palette_id,
        });
    };

    if !palette.contains_material(track.material_id) {
        return Err(Error::TrackMaterial {
            track: track_index,
            material_id: track.material_id,
        });
    }

    let Some(property) = palette.property(track.property_id) else {
        return Err(Error::TrackProperty {
            track: track_index,
            property_id: track.property_id,
        });
    };

    let value_pool = state
        .value_pool(property.value_pool_id)
        .expect("a property names a live value pool");

    if !same_kind(&track.values, value_pool.values()) {
        return Err(Error::TrackValueKind { track: track_index });
    }

    let blends = track.interpolation != VoxInterpolation::Step;

    let numeric = !matches!(
        track.values,
        VoxPaletteTrackValues::Bool(_)
            | VoxPaletteTrackValues::Json(_)
            | VoxPaletteTrackValues::String(_)
    );

    if blends && !numeric {
        return Err(Error::TrackInterpolation { track: track_index });
    }

    check_times(track_index, &track.times)?;

    let (count, bad_value) = match &track.values {
        VoxPaletteTrackValues::Bool(values) => (values.len(), None),

        VoxPaletteTrackValues::Json(values) => (values.len(), None),

        VoxPaletteTrackValues::String(values) => (values.len(), None),

        VoxPaletteTrackValues::Float(values) => (
            values.len(),
            first_bad(values, |_, value| !floats_fit(&[*value], blends)),
        ),

        VoxPaletteTrackValues::Int(values) => (
            values.len(),
            first_bad(values, |_, value| !int_in_domain(value)),
        ),

        VoxPaletteTrackValues::Vec2Float(values) => (
            values.len(),
            first_bad(values, |_, value| !floats_fit(value, blends)),
        ),

        VoxPaletteTrackValues::Vec2Int(values) => (
            values.len(),
            first_bad(values, |_, value| !ints_in_domain(value)),
        ),

        VoxPaletteTrackValues::Vec3Float(values) => (
            values.len(),
            first_bad(values, |_, value| !floats_fit(value, blends)),
        ),

        VoxPaletteTrackValues::Vec3Int(values) => (
            values.len(),
            first_bad(values, |_, value| !ints_in_domain(value)),
        ),

        VoxPaletteTrackValues::Vec4Float(values) => (
            values.len(),
            first_bad(values, |_, value| !floats_fit(value, blends)),
        ),

        VoxPaletteTrackValues::Vec4Int(values) => (
            values.len(),
            first_bad(values, |_, value| !ints_in_domain(value)),
        ),
    };

    check_value_count(track_index, count, &track.times, track.interpolation)?;

    match bad_value {
        Some(value) => Err(Error::TrackValue {
            track: track_index,
            value,
        }),

        None => Ok(()),
    }
}

fn check_times(track_index: VoxTrackIndex, times: &[f64]) -> Result<()> {
    let Some(&first) = times.first() else {
        return Err(Error::EmptyTrack { track: track_index });
    };

    if !first.is_finite() || first < 0.0 {
        return Err(Error::TrackTime {
            track: track_index,
            key: 0,
        });
    }

    for (key, pair) in times.windows(2).enumerate() {
        if !pair[1].is_finite() || pair[1] <= pair[0] {
            return Err(Error::TrackTime {
                track: track_index,
                key: key + 1,
            });
        }
    }

    Ok(())
}

fn check_value_count(
    track_index: VoxTrackIndex,
    values: usize,
    times: &[f64],
    interpolation: VoxInterpolation,
) -> Result<()> {
    let per_key = match interpolation {
        VoxInterpolation::Step | VoxInterpolation::Linear => 1,
        VoxInterpolation::CubicSpline => 3,
    };

    let expected = times.len() * per_key;
    if values != expected {
        return Err(Error::TrackValueCount {
            track: track_index,
            values,
            expected,
        });
    }

    Ok(())
}

/// Whether value `index` is a key's value rather than a cubic spline's
/// tangent.
fn is_key_value(interpolation: VoxInterpolation, index: usize) -> bool {
    interpolation != VoxInterpolation::CubicSpline || index % 3 == 1
}

/// The index of the first value `bad` flags.
fn first_bad<T>(values: &[T], bad: impl Fn(usize, &T) -> bool) -> Option<usize> {
    values
        .iter()
        .enumerate()
        .find_map(|(index, value)| bad(index, value).then_some(index))
}

/// Whether a float value fits a palette track.
fn floats_fit<const N: usize>(components: &[f64; N], blends: bool) -> bool {
    if blends {
        components.iter().all(|component| component.is_finite())
    } else {
        floats_in_domain(components)
    }
}

/// Whether a track's values are of the kind a value pool holds.
fn same_kind(values: &VoxPaletteTrackValues, pool_values: VoxValuePoolValues<'_>) -> bool {
    matches!(
        (values, pool_values),
        (VoxPaletteTrackValues::Bool(_), VoxValuePoolValues::Bool(_))
            | (
                VoxPaletteTrackValues::Float(_),
                VoxValuePoolValues::Float(_)
            )
            | (VoxPaletteTrackValues::Int(_), VoxValuePoolValues::Int(_))
            | (VoxPaletteTrackValues::Json(_), VoxValuePoolValues::Json(_))
            | (
                VoxPaletteTrackValues::String(_),
                VoxValuePoolValues::String(_)
            )
            | (
                VoxPaletteTrackValues::Vec2Float(_),
                VoxValuePoolValues::Vec2Float(_)
            )
            | (
                VoxPaletteTrackValues::Vec2Int(_),
                VoxValuePoolValues::Vec2Int(_)
            )
            | (
                VoxPaletteTrackValues::Vec3Float(_),
                VoxValuePoolValues::Vec3Float(_)
            )
            | (
                VoxPaletteTrackValues::Vec3Int(_),
                VoxValuePoolValues::Vec3Int(_)
            )
            | (
                VoxPaletteTrackValues::Vec4Float(_),
                VoxValuePoolValues::Vec4Float(_)
            )
            | (
                VoxPaletteTrackValues::Vec4Int(_),
                VoxValuePoolValues::Vec4Int(_)
            )
    )
}
