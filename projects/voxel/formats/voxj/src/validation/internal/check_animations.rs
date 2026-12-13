use crate::{
    MAX_INT_MAGNITUDE, VoxjClip, VoxjFlipbookTrack, VoxjHierarchyNode, VoxjInterpolation,
    VoxjPaletteTrack, VoxjPaletteTrackValue, VoxjRigidTrack, VoxjRuntimeState, VoxjValuePool,
    validation::{Check, ROTATION_TOLERANCE},
};
use std::collections::HashSet;

/// Reports each way a clip breaks [`Check::Animations`].
pub fn check_animations(state: &VoxjRuntimeState, failures: &mut Vec<(Check, String)>) {
    for (clip_index, clip) in state.animations.iter().enumerate() {
        check_clip(state, clip_index, clip, failures);
    }
}

fn check_clip(
    state: &VoxjRuntimeState,
    clip_index: usize,
    clip: &VoxjClip,
    failures: &mut Vec<(Check, String)>,
) {
    let mut rigid_targets = HashSet::new();

    for (track_index, track) in clip.rigid_tracks.iter().enumerate() {
        let track_name = format!("clip {clip_index} rigid track {track_index}");
        let (node, path) = rigid_target(track);

        if !rigid_targets.insert((node, path)) {
            failures.push(failure(format!(
                "{track_name} drives hierarchy node {node}'s {path}, which an earlier track drives"
            )));
        }

        check_rigid_track(state, &track_name, track, failures);
    }

    let mut flipbook_targets = HashSet::new();

    for (track_index, track) in clip.flipbook_tracks.iter().enumerate() {
        let track_name = format!("clip {clip_index} flipbook track {track_index}");

        if !flipbook_targets.insert(track.node) {
            failures.push(failure(format!(
                "{track_name} drives flipbook {}, which an earlier track drives",
                track.node
            )));
        }

        check_flipbook_track(state, &track_name, track, failures);
    }

    let mut palette_targets = HashSet::new();

    for (track_index, track) in clip.palette_tracks.iter().enumerate() {
        let track_name = format!("clip {clip_index} palette track {track_index}");

        if !palette_targets.insert((track.palette, track.material, track.property)) {
            failures.push(failure(format!(
                "{track_name} drives palette {} material {} property {}, which an earlier track drives",
                track.palette, track.material, track.property
            )));
        }

        check_palette_track(state, &track_name, track, failures);
    }
}

/// The node and transform field a rigid track drives.
fn rigid_target(track: &VoxjRigidTrack) -> (usize, &'static str) {
    match track {
        VoxjRigidTrack::Position { node, .. } => (*node, "position"),
        VoxjRigidTrack::Rotation { node, .. } => (*node, "rotation"),
        VoxjRigidTrack::Scale { node, .. } => (*node, "scale"),
    }
}

/// Rigid values follow the transform rules, except that a cubic spline's
/// tangents need only be finite.
fn check_rigid_track(
    state: &VoxjRuntimeState,
    track_name: &str,
    track: &VoxjRigidTrack,
    failures: &mut Vec<(Check, String)>,
) {
    let (node, _) = rigid_target(track);

    if node >= state.nodes.len() {
        failures.push(failure(format!(
            "{track_name} drives hierarchy node {node}, but the document has {} nodes",
            state.nodes.len()
        )));
    }

    let reported = failures.len();

    match track {
        VoxjRigidTrack::Position {
            interpolation,
            times,
            values,
            ..
        } => {
            check_keys(track_name, times, values.len(), *interpolation, failures);

            for (value_index, value) in values.iter().enumerate() {
                if !value.iter().all(|component| component.is_finite()) {
                    failures.push(failure(format!(
                        "{track_name} value {value_index} is not finite"
                    )));
                }
            }
        }

        VoxjRigidTrack::Rotation {
            interpolation,
            times,
            values,
            ..
        } => {
            check_keys(track_name, times, values.len(), *interpolation, failures);

            for (value_index, value) in values.iter().enumerate() {
                if !value.iter().all(|component| component.is_finite()) {
                    failures.push(failure(format!(
                        "{track_name} value {value_index} is not finite"
                    )));
                    continue;
                }

                if !is_key_value(*interpolation, value_index) {
                    continue;
                }

                let length_squared = value
                    .iter()
                    .map(|component| component * component)
                    .sum::<f64>();
                if (length_squared - 1.0).abs() > ROTATION_TOLERANCE {
                    failures.push(failure(format!(
                        "{track_name} value {value_index} is not a unit quaternion \
                         (length squared {length_squared})"
                    )));
                }
            }
        }

        VoxjRigidTrack::Scale {
            interpolation,
            times,
            values,
            ..
        } => {
            check_keys(track_name, times, values.len(), *interpolation, failures);

            for (value_index, value) in values.iter().enumerate() {
                if !value.iter().all(|component| component.is_finite()) {
                    failures.push(failure(format!(
                        "{track_name} value {value_index} is not finite"
                    )));
                } else if is_key_value(*interpolation, value_index) && value.contains(&0.0) {
                    failures.push(failure(format!(
                        "{track_name} value {value_index} has a scale component of zero"
                    )));
                }
            }
        }
    }

    if failures.len() > reported {
        return;
    }

    match track {
        VoxjRigidTrack::Position {
            interpolation,
            times,
            values,
            ..
        } => {
            let limit = CurveLimit::Finite;
            check_curve(
                track_name,
                times,
                *interpolation,
                limit,
                |index| values[index],
                failures,
            );
        }

        VoxjRigidTrack::Rotation {
            interpolation,
            times,
            values,
            ..
        } => {
            let limit = CurveLimit::Finite;
            check_curve(
                track_name,
                times,
                *interpolation,
                limit,
                |index| values[index],
                failures,
            );
        }

        VoxjRigidTrack::Scale {
            interpolation,
            times,
            values,
            ..
        } => {
            let limit = CurveLimit::NonZero;
            check_curve(
                track_name,
                times,
                *interpolation,
                limit,
                |index| values[index],
                failures,
            );
        }
    }
}

fn check_flipbook_track(
    state: &VoxjRuntimeState,
    track_name: &str,
    track: &VoxjFlipbookTrack,
    failures: &mut Vec<(Check, String)>,
) {
    check_keys(
        track_name,
        &track.times,
        track.frames.len(),
        VoxjInterpolation::Step,
        failures,
    );

    let frames = match state.nodes.get(track.node) {
        None => {
            failures.push(failure(format!(
                "{track_name} drives hierarchy node {}, but the document has {} nodes",
                track.node,
                state.nodes.len()
            )));
            return;
        }

        Some(VoxjHierarchyNode::Node { .. }) => {
            failures.push(failure(format!(
                "{track_name} drives hierarchy node {}, which is not a flipbook",
                track.node
            )));
            return;
        }

        Some(VoxjHierarchyNode::Flipbook { frames, .. }) => frames,
    };

    for (key, &frame) in track.frames.iter().enumerate() {
        if frame >= frames.len() {
            failures.push(failure(format!(
                "{track_name} key {key} shows frame {frame}, but flipbook {} has {} frames",
                track.node,
                frames.len()
            )));
        }
    }
}

/// A property whose value pool is out of range skips the value checks because
/// the palette check reports it.
fn check_palette_track(
    state: &VoxjRuntimeState,
    track_name: &str,
    track: &VoxjPaletteTrack,
    failures: &mut Vec<(Check, String)>,
) {
    let reported = failures.len();

    check_keys(
        track_name,
        &track.times,
        track.values.len(),
        track.interpolation,
        failures,
    );

    let Some(palette) = state.palettes.get(track.palette) else {
        failures.push(failure(format!(
            "{track_name} drives palette {}, but the document has {} palettes",
            track.palette,
            state.palettes.len()
        )));
        return;
    };

    if track.material >= palette.materials.len() {
        failures.push(failure(format!(
            "{track_name} drives material {}, but palette {} has {} materials",
            track.material,
            track.palette,
            palette.materials.len()
        )));
    }

    let Some(property) = palette.properties.get(track.property) else {
        failures.push(failure(format!(
            "{track_name} drives property {}, but palette {} has {} properties",
            track.property,
            track.palette,
            palette.properties.len()
        )));
        return;
    };

    let Some(value_pool) = state.value_pools.get(property.value_pool) else {
        return;
    };

    let blends = track.interpolation != VoxjInterpolation::Step;

    let float_kind = matches!(
        value_pool,
        VoxjValuePool::Float(_)
            | VoxjValuePool::Vec2Float(_)
            | VoxjValuePool::Vec3Float(_)
            | VoxjValuePool::Vec4Float(_)
    );

    if blends
        && matches!(
            value_pool,
            VoxjValuePool::Bool(_) | VoxjValuePool::Json(_) | VoxjValuePool::String(_)
        )
    {
        failures.push(failure(format!(
            "{track_name} blends property {}, whose value pool kind only steps",
            track.property
        )));
    }

    let values = match value_pool.read_palette_track_values(&track.values) {
        Ok(values) => values,

        Err(value_index) => {
            failures.push(failure(format!(
                "{track_name} value {value_index} does not fit property {}'s value pool kind",
                track.property
            )));
            return;
        }
    };

    if blends && float_kind {
        for (value_index, value) in track.values.iter().enumerate() {
            if holds_infinity(value) {
                failures.push(failure(format!(
                    "{track_name} value {value_index} is infinite, but a blended value is finite"
                )));
            }
        }
    }

    if failures.len() > reported {
        return;
    }

    let (times, interpolation) = (&track.times, track.interpolation);

    let (finite, int) = (CurveLimit::Finite, CurveLimit::Int);

    match &values {
        VoxjValuePool::Bool(_) | VoxjValuePool::Json(_) | VoxjValuePool::String(_) => {}

        VoxjValuePool::Float(values) => {
            check_curve(
                track_name,
                times,
                interpolation,
                finite,
                |index| [values[index]],
                failures,
            );
        }

        VoxjValuePool::Int(values) => {
            check_curve(
                track_name,
                times,
                interpolation,
                int,
                |index| [values[index] as f64],
                failures,
            );
        }

        VoxjValuePool::Vec2Float(values) => {
            check_curve(
                track_name,
                times,
                interpolation,
                finite,
                |index| values[index],
                failures,
            );
        }

        VoxjValuePool::Vec2Int(values) => {
            check_curve(
                track_name,
                times,
                interpolation,
                int,
                |index| values[index].map(|value| value as f64),
                failures,
            );
        }

        VoxjValuePool::Vec3Float(values) => {
            check_curve(
                track_name,
                times,
                interpolation,
                finite,
                |index| values[index],
                failures,
            );
        }

        VoxjValuePool::Vec3Int(values) => {
            check_curve(
                track_name,
                times,
                interpolation,
                int,
                |index| values[index].map(|value| value as f64),
                failures,
            );
        }

        VoxjValuePool::Vec4Float(values) => {
            check_curve(
                track_name,
                times,
                interpolation,
                finite,
                |index| values[index],
                failures,
            );
        }

        VoxjValuePool::Vec4Int(values) => {
            check_curve(
                track_name,
                times,
                interpolation,
                int,
                |index| values[index].map(|value| value as f64),
                failures,
            );
        }
    }
}

/// What a blended curve must stay clear of between keys, beyond overflowing.
#[derive(Clone, Copy)]
enum CurveLimit {
    /// Nothing more.
    Finite,

    /// Zero, which a scale cannot take.
    NonZero,

    /// Anything that rounds past the int range.
    Int,
}

/// Reports each stretch between keys where a component of the curve reaches
/// past `limit`. `value` gives the track's value at an index.
fn check_curve<const N: usize>(
    track_name: &str,
    times: &[f64],
    interpolation: VoxjInterpolation,
    limit: CurveLimit,
    value: impl Fn(usize) -> [f64; N],
    failures: &mut Vec<(Check, String)>,
) {
    for (key, pair) in times.windows(2).enumerate() {
        let span = pair[1] - pair[0];

        let next = key + 1;

        for component in 0..N {
            let range = match interpolation {
                VoxjInterpolation::Step => return,

                VoxjInterpolation::Linear => {
                    let start = value(key)[component];

                    let end = value(next)[component];

                    Some((start.min(end), start.max(end)))
                }

                VoxjInterpolation::CubicSpline => hermite_range(
                    value(3 * key + 1)[component],
                    value(3 * key + 2)[component] * span,
                    value(3 * key + 4)[component],
                    value(3 * key + 3)[component] * span,
                ),
            };

            let message = match (range, limit) {
                (None, _) => format!("{track_name} can overflow between keys {key} and {next}"),

                (Some((low, high)), CurveLimit::NonZero) if low <= 0.0 && high >= 0.0 => {
                    format!("{track_name} reaches a zero scale between keys {key} and {next}")
                }

                (Some((low, high)), CurveLimit::Int)
                    if !rounds_into_int(low) || !rounds_into_int(high) =>
                {
                    format!("{track_name} leaves the int range between keys {key} and {next}")
                }

                (Some(_), _) => continue,
            };

            failures.push(failure(message));

            break;
        }
    }
}

/// The cubic Hermite curve from `start` to `end` at `fraction` of the way,
/// with slopes counting change per whole stretch.
fn hermite_value(start: f64, start_slope: f64, end: f64, end_slope: f64, fraction: f64) -> f64 {
    let square = fraction * fraction;

    let cube = square * fraction;

    (2.0 * cube - 3.0 * square + 1.0) * start
        + (cube - 2.0 * square + fraction) * start_slope
        + (3.0 * square - 2.0 * cube) * end
        + (cube - square) * end_slope
}

/// The lowest and highest values [`hermite_value`] reaches across its stretch,
/// or `None` if it can overflow. The extremes sit at the ends or where the
/// slope is zero.
fn hermite_range(start: f64, start_slope: f64, end: f64, end_slope: f64) -> Option<(f64, f64)> {
    // The slope is `3a t^2 + 2b t + c`.
    let a = 2.0 * start + start_slope - 2.0 * end + end_slope;

    let b = 3.0 * end - 3.0 * start - 2.0 * start_slope - end_slope;

    let c = start_slope;

    if !(a.is_finite() && b.is_finite()) {
        return None;
    }

    let mut fractions = vec![0.0, 1.0];

    if a == 0.0 {
        if b != 0.0 {
            fractions.push(-c / (2.0 * b));
        }
    } else {
        let discriminant = b * b - 3.0 * a * c;

        if discriminant >= 0.0 {
            let root = discriminant.sqrt();

            fractions.push((-b + root) / (3.0 * a));

            fractions.push((-b - root) / (3.0 * a));
        }
    }

    let mut range: Option<(f64, f64)> = None;

    for fraction in fractions {
        if !(0.0..=1.0).contains(&fraction) {
            continue;
        }

        let value = hermite_value(start, start_slope, end, end_slope, fraction);

        if !value.is_finite() {
            return None;
        }

        range = Some(match range {
            Some((low, high)) => (low.min(value), high.max(value)),
            None => (value, value),
        });
    }

    range
}

/// Whether `value` rounds to an integer within the int range.
fn rounds_into_int(value: f64) -> bool {
    let rounded = value.round();

    rounded.is_finite() && rounded.abs() <= MAX_INT_MAGNITUDE as f64
}

fn check_keys(
    track_name: &str,
    times: &[f64],
    values: usize,
    interpolation: VoxjInterpolation,
    failures: &mut Vec<(Check, String)>,
) {
    let Some(&first) = times.first() else {
        failures.push(failure(format!("{track_name} has no keys")));
        return;
    };

    if !first.is_finite() || first < 0.0 {
        failures.push(failure(format!(
            "{track_name} key 0 time {first} is not a finite time at or after 0"
        )));
    }

    for (key, pair) in times.windows(2).enumerate() {
        if !pair[1].is_finite() || pair[1] <= pair[0] {
            failures.push(failure(format!(
                "{track_name} key {} time {} does not follow the time before it",
                key + 1,
                pair[1]
            )));
        }
    }

    let per_key = match interpolation {
        VoxjInterpolation::Step | VoxjInterpolation::Linear => 1,
        VoxjInterpolation::CubicSpline => 3,
    };

    let expected = times.len() * per_key;
    if values != expected {
        failures.push(failure(format!(
            "{track_name} holds {values} values for {} keys, but expected {expected}",
            times.len()
        )));
    }
}

/// Whether value `index` is a key's value rather than a cubic spline's
/// tangent.
fn is_key_value(interpolation: VoxjInterpolation, index: usize) -> bool {
    interpolation != VoxjInterpolation::CubicSpline || index % 3 == 1
}

/// Whether a float value, or any component of a float vector, is an infinity
/// sentinel, the only text a float value can hold.
fn holds_infinity(value: &VoxjPaletteTrackValue) -> bool {
    match value {
        VoxjPaletteTrackValue::Text(_) => true,
        VoxjPaletteTrackValue::Array(components) => components.iter().any(holds_infinity),
        _ => false,
    }
}

fn failure(message: String) -> (Check, String) {
    (Check::Animations, message)
}

#[cfg(all(test, feature = "impl"))]
mod tests {
    use crate::{
        DependenciesImpl, VoxjClip, VoxjFile, VoxjFlipbookTrack, VoxjInterpolation,
        VoxjPaletteTrack, VoxjPaletteTrackValue, VoxjProperty, VoxjRigidTrack, VoxjValuePool,
        test::{flipbook, valid_file},
        validation::{Check, collect_voxj_failures},
    };

    /// [`valid_file`] plus a flipbook, node 2, and float, string, and int
    /// properties, 1 to 3, on its palette.
    fn animatable_file() -> VoxjFile {
        let mut file = valid_file();
        let state = &mut file.main.runtime_state;

        state.nodes.push(flipbook(0, vec![0]));

        state
            .value_pools
            .push(VoxjValuePool::String(vec!["low".to_owned()]));

        state.value_pools.push(VoxjValuePool::Int(vec![0]));

        let palette = &mut state.palettes[0];

        for (name, value_pool) in [("emissiveStrength", 1), ("label", 2), ("count", 3)] {
            palette.properties.push(VoxjProperty {
                name: name.to_owned(),
                value_pool,
            });
        }

        for row in &mut palette.materials {
            row.extend([0, 0, 0]);
        }

        file
    }

    /// One key time per value, or per three values under a cubic spline.
    fn times(values: usize, interpolation: VoxjInterpolation) -> Vec<f64> {
        let per_key = match interpolation {
            VoxjInterpolation::CubicSpline => 3,
            _ => 1,
        };

        (0..values / per_key).map(|key| key as f64).collect()
    }

    fn turn(
        node: usize,
        interpolation: VoxjInterpolation,
        values: Vec<[f64; 4]>,
    ) -> VoxjRigidTrack {
        VoxjRigidTrack::Rotation {
            node,
            interpolation,
            times: times(values.len(), interpolation),
            values,
        }
    }

    fn palette_track(
        property: usize,
        interpolation: VoxjInterpolation,
        values: Vec<VoxjPaletteTrackValue>,
    ) -> VoxjPaletteTrack {
        VoxjPaletteTrack {
            palette: 0,
            material: 1,
            property,
            interpolation,
            times: times(values.len(), interpolation),
            values,
        }
    }

    /// The animations failures `clip` raises in [`animatable_file`].
    fn failures(clip: VoxjClip) -> Vec<String> {
        let mut file = animatable_file();
        file.main.runtime_state.animations.push(clip);

        collect_voxj_failures(&DependenciesImpl, &file)
            .into_iter()
            .map(|(check, message)| {
                assert_eq!(check, Check::Animations, "{message}");
                message
            })
            .collect()
    }

    fn clip(
        rigid_tracks: Vec<VoxjRigidTrack>,
        flipbook_tracks: Vec<VoxjFlipbookTrack>,
        palette_tracks: Vec<VoxjPaletteTrack>,
    ) -> VoxjClip {
        VoxjClip {
            name: "c".to_owned(),
            rigid_tracks,
            flipbook_tracks,
            palette_tracks,
        }
    }

    #[test]
    fn accepts_each_kind_of_track() {
        let identity = [0.0, 0.0, 0.0, 1.0];

        let messages = failures(clip(
            vec![turn(
                0,
                VoxjInterpolation::Linear,
                vec![identity, [0.0, 0.0, 1.0, 0.0]],
            )],
            vec![VoxjFlipbookTrack {
                node: 2,
                times: vec![0.0, 0.5],
                frames: vec![0, 0],
            }],
            vec![
                palette_track(
                    1,
                    VoxjInterpolation::Linear,
                    vec![
                        VoxjPaletteTrackValue::Int(1),
                        VoxjPaletteTrackValue::Float(4.5),
                    ],
                ),
                palette_track(
                    2,
                    VoxjInterpolation::Step,
                    vec![VoxjPaletteTrackValue::Text("high".to_owned())],
                ),
                palette_track(
                    3,
                    VoxjInterpolation::CubicSpline,
                    vec![VoxjPaletteTrackValue::Int(0); 3],
                ),
            ],
        ));

        assert_eq!(messages, Vec::<String>::new());
    }

    #[test]
    fn rejects_a_curve_that_reaches_a_bad_value() {
        let max = (1_i64 << 53) - 1;

        let flip = |node, interpolation| VoxjRigidTrack::Scale {
            node,
            interpolation,
            times: vec![0.0, 1.0],
            values: vec![[1.0, 1.0, 1.0], [-1.0, 1.0, 1.0]],
        };

        let overshoot = palette_track(
            3,
            VoxjInterpolation::CubicSpline,
            [0, max, max, -max, max, 0]
                .map(VoxjPaletteTrackValue::Int)
                .to_vec(),
        );

        // A two-second stretch doubles the tangent past the largest float.
        let mut overflow = palette_track(
            1,
            VoxjInterpolation::CubicSpline,
            [0.0, 0.0, f64::MAX, 0.0, 0.0, 0.0]
                .map(VoxjPaletteTrackValue::Float)
                .to_vec(),
        );
        overflow.times = vec![0.0, 2.0];

        let messages = failures(clip(
            vec![
                flip(0, VoxjInterpolation::Linear),
                flip(1, VoxjInterpolation::Step),
            ],
            vec![],
            vec![overshoot, overflow],
        ));

        assert_eq!(
            messages,
            [
                "clip 0 rigid track 0 reaches a zero scale between keys 0 and 1",
                "clip 0 palette track 0 leaves the int range between keys 0 and 1",
                "clip 0 palette track 1 can overflow between keys 0 and 1",
            ]
        );
    }

    #[test]
    fn rejects_targets_that_do_not_resolve() {
        let identity = [0.0, 0.0, 0.0, 1.0];

        let mut stray_palette = palette_track(
            1,
            VoxjInterpolation::Step,
            vec![VoxjPaletteTrackValue::Int(1)],
        );
        stray_palette.palette = 4;

        let mut stray_material = palette_track(
            1,
            VoxjInterpolation::Step,
            vec![VoxjPaletteTrackValue::Int(1)],
        );
        stray_material.material = 9;

        let messages = failures(clip(
            vec![turn(9, VoxjInterpolation::Step, vec![identity])],
            vec![VoxjFlipbookTrack {
                node: 0,
                times: vec![0.0],
                frames: vec![0],
            }],
            vec![
                stray_palette,
                stray_material,
                palette_track(
                    9,
                    VoxjInterpolation::Step,
                    vec![VoxjPaletteTrackValue::Int(1)],
                ),
            ],
        ));

        assert_eq!(
            messages,
            [
                "clip 0 rigid track 0 drives hierarchy node 9, but the document has 3 nodes",
                "clip 0 flipbook track 0 drives hierarchy node 0, which is not a flipbook",
                "clip 0 palette track 0 drives palette 4, but the document has 1 palettes",
                "clip 0 palette track 1 drives material 9, but palette 0 has 4 materials",
                "clip 0 palette track 2 drives property 9, but palette 0 has 4 properties",
            ]
        );
    }

    #[test]
    fn rejects_a_second_track_on_one_target() {
        let identity = [0.0, 0.0, 0.0, 1.0];
        let step = |property| {
            palette_track(
                property,
                VoxjInterpolation::Step,
                vec![VoxjPaletteTrackValue::Int(1)],
            )
        };

        let messages = failures(clip(
            vec![
                turn(0, VoxjInterpolation::Step, vec![identity]),
                turn(0, VoxjInterpolation::Step, vec![identity]),
            ],
            vec![],
            vec![step(1), step(1)],
        ));

        assert_eq!(
            messages,
            [
                "clip 0 rigid track 1 drives hierarchy node 0's rotation, which an earlier track drives",
                "clip 0 palette track 1 drives palette 0 material 1 property 1, which an earlier track drives",
            ]
        );
    }

    #[test]
    fn rejects_malformed_keys() {
        let identity = [0.0, 0.0, 0.0, 1.0];

        let empty = turn(0, VoxjInterpolation::Step, vec![]);

        let short = VoxjRigidTrack::Rotation {
            node: 1,
            interpolation: VoxjInterpolation::CubicSpline,
            times: vec![0.0, 1.0],
            values: vec![identity; 2],
        };

        let backwards = VoxjFlipbookTrack {
            node: 2,
            times: vec![-1.0, 1.0, 1.0],
            frames: vec![0, 0, 0],
        };

        let messages = failures(clip(vec![empty, short], vec![backwards], vec![]));

        assert_eq!(
            messages,
            [
                "clip 0 rigid track 0 has no keys",
                "clip 0 rigid track 1 holds 2 values for 2 keys, but expected 6",
                "clip 0 flipbook track 0 key 0 time -1 is not a finite time at or after 0",
                "clip 0 flipbook track 0 key 2 time 1 does not follow the time before it",
            ]
        );
    }

    #[test]
    fn rigid_keys_follow_the_transform_rules_and_tangents_need_only_be_finite() {
        let identity = [0.0, 0.0, 0.0, 1.0];
        let stretched = [0.0, 0.0, 0.0, 2.0];

        let scale = VoxjRigidTrack::Scale {
            node: 0,
            interpolation: VoxjInterpolation::CubicSpline,
            times: vec![0.0],
            values: vec![[0.0; 3], [1.0, 0.0, 1.0], [0.0; 3]],
        };

        let messages = failures(clip(
            vec![
                turn(
                    0,
                    VoxjInterpolation::CubicSpline,
                    vec![stretched, identity, stretched],
                ),
                turn(1, VoxjInterpolation::Linear, vec![stretched]),
                scale,
            ],
            vec![],
            vec![],
        ));

        assert_eq!(
            messages,
            [
                "clip 0 rigid track 1 value 0 is not a unit quaternion (length squared 4)",
                "clip 0 rigid track 2 value 1 has a scale component of zero",
            ]
        );
    }

    #[test]
    fn rejects_a_frame_the_flipbook_lacks() {
        let messages = failures(clip(
            vec![],
            vec![VoxjFlipbookTrack {
                node: 2,
                times: vec![0.0],
                frames: vec![1],
            }],
            vec![],
        ));

        assert_eq!(
            messages,
            ["clip 0 flipbook track 0 key 0 shows frame 1, but flipbook 2 has 1 frames"]
        );
    }

    #[test]
    fn palette_values_take_the_property_kind() {
        let messages = failures(clip(
            vec![],
            vec![],
            vec![
                palette_track(
                    3,
                    VoxjInterpolation::Step,
                    vec![VoxjPaletteTrackValue::Float(1.0)],
                ),
                palette_track(
                    1,
                    VoxjInterpolation::Step,
                    vec![
                        VoxjPaletteTrackValue::Int(1),
                        VoxjPaletteTrackValue::Text("high".to_owned()),
                    ],
                ),
                palette_track(
                    2,
                    VoxjInterpolation::Linear,
                    vec![VoxjPaletteTrackValue::Text("high".to_owned())],
                ),
                palette_track(
                    0,
                    VoxjInterpolation::Linear,
                    vec![VoxjPaletteTrackValue::Array(vec![
                        VoxjPaletteTrackValue::Int(0),
                        VoxjPaletteTrackValue::Int(0),
                        VoxjPaletteTrackValue::Text("inf".to_owned()),
                        VoxjPaletteTrackValue::Int(1),
                    ])],
                ),
            ],
        ));

        assert_eq!(
            messages,
            [
                "clip 0 palette track 0 value 0 does not fit property 3's value pool kind",
                "clip 0 palette track 1 value 1 does not fit property 1's value pool kind",
                "clip 0 palette track 2 blends property 2, whose value pool kind only steps",
                "clip 0 palette track 3 value 0 is infinite, but a blended value is finite",
            ]
        );
    }

    #[test]
    fn a_stepped_float_can_hold_an_infinity() {
        let messages = failures(clip(
            vec![],
            vec![],
            vec![palette_track(
                1,
                VoxjInterpolation::Step,
                vec![VoxjPaletteTrackValue::Text("-inf".to_owned())],
            )],
        ));

        assert_eq!(messages, Vec::<String>::new());
    }
}
