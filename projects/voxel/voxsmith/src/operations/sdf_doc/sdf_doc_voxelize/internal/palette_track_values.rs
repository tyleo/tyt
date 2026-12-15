use crate::operations::sdf_doc::{
    ArgumentCheck, MOST_INT, SdfCustomValue, SdfMaterialProperties, range_expectation, vox_value,
};
use branded_id::IdSlice;
use meshdoc::material::{
    BASE_COLOR, EMISSIVE_COLOR, EMISSIVE_STRENGTH, IOR, METALLIC, MaterialRange,
    OCCLUSION_STRENGTH, ROUGHNESS, TRANSMISSION, scalar_range,
};
use sdfcore::{BSdfMaterial, SdfInterpolation, SdfPaletteTrack, SdfPaletteTrackValue, SdfValue};
use std::result::Result as StdResult;
use voxcore::{VoxPaletteTrackValues, VoxValue, hermite_range};

/// The range of each channel of a named color.
const CHANNEL: MaterialRange = MaterialRange {
    min: 0.0,
    max: Some(1.0),
    admits_zero: false,
};

/// The voxj values of `track`, in the kind its property takes in
/// `materials`. Errors through `check` on a value outside the property's form,
/// a blend of a property that only steps, or a key or a curve between keys
/// outside a named property's range.
pub fn palette_track_values(
    check: &ArgumentCheck,
    track: &SdfPaletteTrack,
    materials: &IdSlice<BSdfMaterial, SdfMaterialProperties>,
) -> StdResult<VoxPaletteTrackValues, String> {
    let name = track.property.as_str();
    let read = Reader { check, track };

    // A named property reads as a custom property of its kind.
    let (kind, range) = match name {
        BASE_COLOR => (SdfCustomValue::FloatVector(vec![0.0; 4]), Some(CHANNEL)),

        EMISSIVE_COLOR => (SdfCustomValue::FloatVector(vec![0.0; 3]), Some(CHANNEL)),

        EMISSIVE_STRENGTH | IOR | METALLIC | OCCLUSION_STRENGTH | ROUGHNESS | TRANSMISSION => (
            SdfCustomValue::Float(0.0),
            Some(scalar_range(name).expect("every named number has a range")),
        ),

        _ => {
            let Some(kind) = materials[track.material_id.to_usize_id()].custom.get(name) else {
                return Err(check.fail(
                    "property",
                    "a named property or a custom property a material sets",
                    format!("{name:?}"),
                ));
            };

            (kind.clone(), None)
        }
    };

    let values = values_of_kind(&read, &kind)?;

    if let Some(range) = range {
        let components: Vec<Vec<f64>> = match &values {
            VoxPaletteTrackValues::Float(numbers) => {
                numbers.iter().map(|number| vec![*number]).collect()
            }

            VoxPaletteTrackValues::Vec3Float(colors) => {
                colors.iter().map(|color| color.to_vec()).collect()
            }

            VoxPaletteTrackValues::Vec4Float(colors) => {
                colors.iter().map(|color| color.to_vec()).collect()
            }

            _ => unreachable!("a named property holds numbers"),
        };

        read.within(&components, range)?;
    }

    Ok(values)
}

/// The values of a track on a property holding `kind`.
fn values_of_kind(
    read: &Reader,
    kind: &SdfCustomValue,
) -> StdResult<VoxPaletteTrackValues, String> {
    Ok(match kind {
        SdfCustomValue::Bool(_) => {
            read.steps("bool")?;

            VoxPaletteTrackValues::Bool(read.each("true or false", boolean)?)
        }

        SdfCustomValue::Float(_) => VoxPaletteTrackValues::Float(read.each("a number", number)?),

        SdfCustomValue::FloatVector(vector) => {
            let form = format!("an array of {} numbers", vector.len());

            match vector.len() {
                2 => VoxPaletteTrackValues::Vec2Float(read.each(&form, numbers::<2>)?),
                3 => VoxPaletteTrackValues::Vec3Float(read.each(&form, numbers::<3>)?),
                _ => VoxPaletteTrackValues::Vec4Float(read.each(&form, numbers::<4>)?),
            }
        }

        SdfCustomValue::Int(_) => {
            VoxPaletteTrackValues::Int(read.each("a whole number within 2^53 - 1", int)?)
        }

        SdfCustomValue::IntVector(vector) => {
            let form = format!("an array of {} whole numbers within 2^53 - 1", vector.len());

            match vector.len() {
                2 => VoxPaletteTrackValues::Vec2Int(read.each(&form, ints::<2>)?),
                3 => VoxPaletteTrackValues::Vec3Int(read.each(&form, ints::<3>)?),
                _ => VoxPaletteTrackValues::Vec4Int(read.each(&form, ints::<4>)?),
            }
        }

        SdfCustomValue::Json(_) => {
            read.steps("json")?;

            VoxPaletteTrackValues::Json(read.each("any value", |value| Some(json(value)))?)
        }

        SdfCustomValue::Text(_) => {
            read.steps("string")?;

            VoxPaletteTrackValues::String(read.each("a string", text)?)
        }
    })
}

/// Reads the values of one track.
struct Reader<'a> {
    check: &'a ArgumentCheck<'a>,

    track: &'a SdfPaletteTrack,
}

impl Reader<'_> {
    /// Errors unless the track steps, as a `kind` property must.
    fn steps(&self, kind: &str) -> StdResult<(), String> {
        let shown = match self.track.interpolation {
            SdfInterpolation::Step => "STEP",
            SdfInterpolation::Linear => "LINEAR",
            SdfInterpolation::CubicSpline => "CUBICSPLINE",
        };

        self.check.expect(
            self.track.interpolation == SdfInterpolation::Step,
            "interpolation",
            &format!("STEP for a {kind} property"),
            shown,
        )
    }

    /// Each value of the track as `read` reads it, a cubic key's tangents
    /// included. Errors on the first that reads `None`, expecting `form`.
    fn each<T>(
        &self,
        form: &str,
        read: impl Fn(&SdfPaletteTrackValue) -> Option<T>,
    ) -> StdResult<Vec<T>, String> {
        self.track
            .values
            .iter()
            .enumerate()
            .map(|(index, entry)| {
                read(entry).ok_or_else(|| {
                    self.check
                        .fail(&format!("values[{index}]"), form, shown(entry))
                })
            })
            .collect()
    }

    /// Errors on the first key, or curve between keys, that leaves `range` in
    /// a component. `values` holds each of the track's values as components:
    /// a number alone, or a color's channels.
    fn within(&self, values: &[Vec<f64>], range: MaterialRange) -> StdResult<(), String> {
        let channels = values[0].len() > 1;
        let expectation = if channels {
            format!("{} in each channel", range_expectation(range))
        } else {
            range_expectation(range)
        };
        let cubic = self.track.interpolation == SdfInterpolation::CubicSpline;

        for (index, value) in values.iter().enumerate() {
            let key = !cubic || index % 3 == 1;

            if key && !value.iter().all(|component| range.contains(*component)) {
                return Err(self.check.fail(
                    &format!("values[{index}]"),
                    &expectation,
                    shown(&self.track.values[index]),
                ));
            }
        }

        for (key, pair) in self.track.times.windows(2).enumerate() {
            let span = pair[1] - pair[0];

            let reached: Vec<Option<(f64, f64)>> = match self.track.interpolation {
                SdfInterpolation::Step => return Ok(()),

                SdfInterpolation::Linear => values[key]
                    .iter()
                    .zip(&values[key + 1])
                    .map(|(start, end)| Some((start.min(*end), start.max(*end))))
                    .collect(),

                SdfInterpolation::CubicSpline => {
                    let [start, out, into, end] = [1, 2, 3, 4].map(|at| &values[3 * key + at]);

                    (0..start.len())
                        .map(|at| {
                            hermite_range(start[at], out[at] * span, end[at], into[at] * span)
                        })
                        .collect()
                }
            };

            for (component, reached) in reached.into_iter().enumerate() {
                let past = match reached {
                    Some((low, high)) => past(range, low, high),
                    None => Some("a value past the float range".to_owned()),
                };

                if let Some(past) = past {
                    let shown = if channels {
                        let channel = ["red", "green", "blue", "alpha"][component];
                        format!("a {channel} of {past}")
                    } else {
                        past
                    };

                    return Err(self.check.fail(
                        &format!("curve from times[{key}] to times[{}]", key + 1),
                        &expectation,
                        shown,
                    ));
                }
            }
        }

        Ok(())
    }
}

/// The part of a curve reaching from `low` to `high` that falls outside
/// `range`, as an error shows it, or `None` when the curve stays within.
fn past(range: MaterialRange, low: f64, high: f64) -> Option<String> {
    let within = |value: f64| value >= range.min && range.max.is_none_or(|max| value <= max);

    if (range.admits_zero && low == 0.0 && high == 0.0) || (within(low) && within(high)) {
        None
    } else if range.max.is_some_and(|max| high > max) {
        Some(high.to_string())
    } else if range.admits_zero && low == 0.0 {
        Some(format!("values from 0 to {high}"))
    } else {
        Some(low.to_string())
    }
}

/// The number in `value`, whether or not it is spelled with a fraction.
fn number(value: &SdfPaletteTrackValue) -> Option<f64> {
    match value {
        SdfPaletteTrackValue::Float(number) => Some(*number),
        SdfPaletteTrackValue::Int(number) => Some(*number as f64),
        _ => None,
    }
}

/// The `N` numbers of the array in `value`.
fn numbers<const N: usize>(value: &SdfPaletteTrackValue) -> Option<[f64; N]> {
    let SdfPaletteTrackValue::Array(values) = value else {
        return None;
    };

    let numbers: Vec<f64> = values.iter().map(number).collect::<Option<_>>()?;

    numbers.try_into().ok()
}

/// The whole number spelled without a fraction in `value`, within `2^53 - 1`.
fn int(value: &SdfPaletteTrackValue) -> Option<i64> {
    match value {
        SdfPaletteTrackValue::Int(number) if (-MOST_INT..=MOST_INT).contains(number) => {
            Some(*number)
        }

        _ => None,
    }
}

/// The `N` whole numbers of the array in `value`, each as [`int`] reads it.
fn ints<const N: usize>(value: &SdfPaletteTrackValue) -> Option<[i64; N]> {
    let SdfPaletteTrackValue::Array(values) = value else {
        return None;
    };

    let ints: Vec<i64> = values.iter().map(int).collect::<Option<_>>()?;

    ints.try_into().ok()
}

/// The boolean in `value`.
fn boolean(value: &SdfPaletteTrackValue) -> Option<bool> {
    match value {
        SdfPaletteTrackValue::Bool(value) => Some(*value),
        _ => None,
    }
}

/// The string in `value`.
fn text(value: &SdfPaletteTrackValue) -> Option<String> {
    match value {
        SdfPaletteTrackValue::Text(text) => Some(text.clone()),
        _ => None,
    }
}

/// `value` as a voxj `json` value.
fn json(value: &SdfPaletteTrackValue) -> VoxValue {
    match value {
        SdfPaletteTrackValue::Array(values) => VoxValue::Array(values.iter().map(json).collect()),
        SdfPaletteTrackValue::Bool(value) => VoxValue::Bool(*value),
        SdfPaletteTrackValue::Float(number) => VoxValue::Number(*number),
        SdfPaletteTrackValue::Int(number) => VoxValue::Number(*number as f64),
        SdfPaletteTrackValue::Null => VoxValue::Null,
        SdfPaletteTrackValue::Object(map) => vox_value(&SdfValue::Object(map.clone())),
        SdfPaletteTrackValue::Text(text) => VoxValue::Text(text.clone()),
    }
}

/// `value` as an error shows it.
fn shown(value: &SdfPaletteTrackValue) -> String {
    match value {
        SdfPaletteTrackValue::Array(values) => {
            let values: Vec<String> = values.iter().map(shown).collect();

            format!("[{}]", values.join(", "))
        }

        SdfPaletteTrackValue::Bool(value) => value.to_string(),
        SdfPaletteTrackValue::Float(number) => format!("{number:?}"),
        SdfPaletteTrackValue::Int(number) => number.to_string(),
        SdfPaletteTrackValue::Null => "null".to_owned(),
        SdfPaletteTrackValue::Object(_) => "an object".to_owned(),
        SdfPaletteTrackValue::Text(text) => format!("{text:?}"),
    }
}

#[cfg(test)]
mod tests {
    use crate::operations::sdf_doc::{ArgumentCheck, material_properties, palette_track_values};
    use branded_id::{IdVec, U32Id};
    use sdfcore::{
        SdfInterpolation, SdfPaletteTrack,
        SdfPaletteTrackValue::{self, Array, Bool, Float, Int, Text},
        SdfProperty, SdfPropertyValue, SdfValue,
    };
    use std::result::Result as StdResult;
    use voxcore::{VoxPaletteTrackValues, VoxValue};

    /// The values of a track on `property` under `interpolation`, with a key
    /// each second from 0, over one material holding the custom properties
    /// `flag`, `tier`, `offset`, `cell`, `loot`, and `label`.
    fn values(
        property: &str,
        interpolation: SdfInterpolation,
        values: Vec<SdfPaletteTrackValue>,
    ) -> StdResult<VoxPaletteTrackValues, String> {
        let per_key = match interpolation {
            SdfInterpolation::CubicSpline => 3,
            SdfInterpolation::Linear | SdfInterpolation::Step => 1,
        };

        let track = SdfPaletteTrack {
            material_id: U32Id::from_u32(0),
            property: property.to_owned(),
            interpolation,
            times: (0..values.len() / per_key).map(|key| key as f64).collect(),
            values,
        };

        let custom = [
            ("flag", SdfPropertyValue::Bool(true)),
            ("tier", SdfPropertyValue::Int(3)),
            ("offset", SdfPropertyValue::Vec2Float([0.5, 1.0])),
            ("cell", SdfPropertyValue::Vec3Int([1, 2, 3])),
            ("loot", SdfPropertyValue::Json(SdfValue::Null)),
            ("label", SdfPropertyValue::String("door".to_owned())),
        ]
        .map(|(name, value)| SdfProperty {
            name: name.to_owned(),
            value,
        });

        let materials = IdVec::from_vec(vec![material_properties(&custom).unwrap()]);

        palette_track_values(&ArgumentCheck::new("track"), &track, &materials)
    }

    /// The error of [`values`] without its `track` prefix.
    fn error(
        property: &str,
        interpolation: SdfInterpolation,
        entries: Vec<SdfPaletteTrackValue>,
    ) -> String {
        values(property, interpolation, entries)
            .unwrap_err()
            .strip_prefix("track ")
            .unwrap()
            .to_owned()
    }

    /// `components` as an array of numbers.
    fn array(components: &[f64]) -> SdfPaletteTrackValue {
        Array(
            components
                .iter()
                .map(|component| Float(*component))
                .collect(),
        )
    }

    #[test]
    fn a_named_property_reads_as_its_kind() {
        assert_eq!(
            values(
                "emissiveStrength",
                SdfInterpolation::Linear,
                vec![Int(1), Float(4.0)]
            ),
            Ok(VoxPaletteTrackValues::Float(vec![1.0, 4.0]))
        );

        assert_eq!(
            values(
                "baseColor",
                SdfInterpolation::CubicSpline,
                vec![
                    array(&[0.0; 4]),
                    array(&[1.0, 0.0, 0.0, 0.0]),
                    array(&[-0.25, 0.0, 0.0, 0.0]),
                ],
            ),
            Ok(VoxPaletteTrackValues::Vec4Float(vec![
                [0.0; 4],
                [1.0, 0.0, 0.0, 0.0],
                [-0.25, 0.0, 0.0, 0.0],
            ]))
        );
    }

    #[test]
    fn a_custom_property_s_values_take_the_kind_the_materials_give_it() {
        for (property, interpolation, entries, expected) in [
            (
                "tier",
                SdfInterpolation::Linear,
                vec![Int(1), Int(-2)],
                VoxPaletteTrackValues::Int(vec![1, -2]),
            ),
            (
                "offset",
                SdfInterpolation::Linear,
                vec![array(&[1.0, 2.0])],
                VoxPaletteTrackValues::Vec2Float(vec![[1.0, 2.0]]),
            ),
            (
                "cell",
                SdfInterpolation::Linear,
                vec![Array(vec![Int(4), Int(5), Int(6)])],
                VoxPaletteTrackValues::Vec3Int(vec![[4, 5, 6]]),
            ),
            (
                "flag",
                SdfInterpolation::Step,
                vec![Bool(false)],
                VoxPaletteTrackValues::Bool(vec![false]),
            ),
            (
                "loot",
                SdfInterpolation::Step,
                vec![Array(vec![Int(1), Text("coin".to_owned())])],
                VoxPaletteTrackValues::Json(vec![VoxValue::Array(vec![
                    VoxValue::Number(1.0),
                    VoxValue::Text("coin".to_owned()),
                ])]),
            ),
            (
                "label",
                SdfInterpolation::Step,
                vec![Text("gate".to_owned())],
                VoxPaletteTrackValues::String(vec!["gate".to_owned()]),
            ),
        ] {
            assert_eq!(
                values(property, interpolation, entries),
                Ok(expected),
                "{property}"
            );
        }
    }

    #[test]
    fn a_value_outside_its_property_s_form_errors() {
        for (property, interpolation, entries, message) in [
            (
                "roughness",
                SdfInterpolation::Step,
                vec![Float(0.5), Float(1.5)],
                "values[1] must be a number from 0 to 1, not 1.5",
            ),
            (
                "emissiveColor",
                SdfInterpolation::Step,
                vec![array(&[1.5, 0.0, 0.0])],
                "values[0] must be a number from 0 to 1 in each channel, not [1.5, 0.0, 0.0]",
            ),
            (
                "baseColor",
                SdfInterpolation::CubicSpline,
                vec![array(&[0.0; 3]), array(&[1.0; 4]), array(&[0.0; 4])],
                "values[0] must be an array of 4 numbers, not [0.0, 0.0, 0.0]",
            ),
            (
                "tier",
                SdfInterpolation::Step,
                vec![Float(1.0)],
                "values[0] must be a whole number within 2^53 - 1, not 1.0",
            ),
            (
                "label",
                SdfInterpolation::Linear,
                vec![Text(String::new())],
                "interpolation must be STEP for a string property, not LINEAR",
            ),
            (
                "glint",
                SdfInterpolation::Step,
                vec![Float(1.0)],
                "property must be a named property or a custom property a material sets, not \
                 \"glint\"",
            ),
        ] {
            assert_eq!(error(property, interpolation, entries), message);
        }
    }

    #[test]
    fn a_blend_between_keys_stays_in_its_property_s_range() {
        // Leaving 0.5 at 2 per second and settling at 1 overshoots to
        // 1 + 1 / 54 two thirds of the way.
        let overshoot = error(
            "roughness",
            SdfInterpolation::CubicSpline,
            vec![Int(0), Float(0.5), Int(2), Int(0), Int(1), Int(0)],
        );

        assert!(
            overshoot.starts_with(
                "curve from times[0] to times[1] must be a number from 0 to 1, not 1.01851851"
            ),
            "{overshoot}"
        );

        assert_eq!(
            error("ior", SdfInterpolation::Linear, vec![Int(0), Float(1.5)]),
            "curve from times[0] to times[1] must be 0 or a number of at least 1, not values \
             from 0 to 1.5"
        );

        assert!(values("ior", SdfInterpolation::Step, vec![Int(0), Float(1.5)]).is_ok());

        // Leaving white with red rising at 1 per second overshoots to
        // 1 + 4 / 27 a third of the way.
        let color = error(
            "baseColor",
            SdfInterpolation::CubicSpline,
            vec![
                array(&[0.0; 4]),
                array(&[1.0; 4]),
                array(&[1.0, 0.0, 0.0, 0.0]),
                array(&[0.0; 4]),
                array(&[1.0; 4]),
                array(&[0.0; 4]),
            ],
        );

        assert!(
            color.starts_with(
                "curve from times[0] to times[1] must be a number from 0 to 1 in each channel, \
                 not a red of 1.148148"
            ),
            "{color}"
        );
    }
}
