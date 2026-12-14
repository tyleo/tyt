use crate::operations::sdf_doc::{ArgumentCheck, SdfCustomValue, SdfMaterialProperties};
use meshdoc::material::{
    BASE_COLOR, EMISSIVE_COLOR, EMISSIVE_STRENGTH, EMISSIVE_STRENGTH_DEFAULT, IOR, IOR_DEFAULT,
    METALLIC, MaterialRange, OCCLUSION_STRENGTH, OCCLUSION_STRENGTH_DEFAULT, ROUGHNESS,
    ROUGHNESS_DEFAULT, TRANSMISSION, TRANSMISSION_DEFAULT, scalar_range,
};
use sdfcore::{SdfProperty, SdfPropertyValue, SdfValue};
use std::{collections::BTreeMap, result::Result as StdResult};
use ty_math::{TyLinSrgbF64, TyLinSrgbaF64};

/// The largest magnitude an `int` holds.
const MOST_INT: i64 = 9_007_199_254_740_991;

/// The properties of a `material` entry holding `properties`. Errors on a named
/// property outside its kind or range, and on a custom property without a name
/// or with an int past `2^53 - 1`.
pub fn material_properties(properties: &[SdfProperty]) -> StdResult<SdfMaterialProperties, String> {
    let check = ArgumentCheck::new("material");

    let mut material = SdfMaterialProperties {
        base_color: TyLinSrgbaF64::new(1.0, 1.0, 1.0, 1.0),
        emissive_color: TyLinSrgbF64::new(0.0, 0.0, 0.0),
        emissive_strength: EMISSIVE_STRENGTH_DEFAULT,
        ior: IOR_DEFAULT,
        metallic: 0.0,
        occlusion_strength: OCCLUSION_STRENGTH_DEFAULT,
        roughness: ROUGHNESS_DEFAULT,
        transmission: TRANSMISSION_DEFAULT,
        custom: BTreeMap::new(),
    };

    for property in properties {
        let name = property.name.as_str();
        let value = &property.value;

        match name {
            BASE_COLOR => {
                let SdfPropertyValue::Vec4Float(channels) = value else {
                    return Err(check.fail(name, "a vec-4-float", kind_shown(value)));
                };
                let [red, green, blue, alpha] = channels_in_unit(check, name, *channels)?;
                material.base_color = TyLinSrgbaF64::new(red, green, blue, alpha);
            }

            EMISSIVE_COLOR => {
                let SdfPropertyValue::Vec3Float(channels) = value else {
                    return Err(check.fail(name, "a vec-3-float", kind_shown(value)));
                };
                let [red, green, blue] = channels_in_unit(check, name, *channels)?;
                material.emissive_color = TyLinSrgbF64::new(red, green, blue);
            }

            EMISSIVE_STRENGTH => material.emissive_strength = scalar(check, name, value)?,

            IOR => material.ior = scalar(check, name, value)?,

            METALLIC => material.metallic = scalar(check, name, value)?,

            OCCLUSION_STRENGTH => material.occlusion_strength = scalar(check, name, value)?,

            ROUGHNESS => material.roughness = scalar(check, name, value)?,

            TRANSMISSION => material.transmission = scalar(check, name, value)?,

            _ => {
                material
                    .custom
                    .insert(name.to_owned(), custom_value(check, name, value)?);
            }
        }
    }

    Ok(material)
}

/// `channels` of the named color `name`. Errors unless each falls from 0 to 1.
fn channels_in_unit<const N: usize>(
    check: ArgumentCheck,
    name: &str,
    channels: [f64; N],
) -> StdResult<[f64; N], String> {
    check.expect(
        channels.iter().all(|channel| (0.0..=1.0).contains(channel)),
        name,
        "numbers from 0 to 1",
        ArgumentCheck::listed(&channels),
    )?;
    Ok(channels)
}

/// The number in `value` for the named property `name`, inside the property's
/// range.
fn scalar(check: ArgumentCheck, name: &str, value: &SdfPropertyValue) -> StdResult<f64, String> {
    let range = scalar_range(name).expect("every named number has a range");

    match value {
        SdfPropertyValue::Float(number) if range.contains(*number) => Ok(*number),
        _ => Err(check.fail(name, &expectation(range), shown(value))),
    }
}

/// `range` as an error states it.
fn expectation(range: MaterialRange) -> String {
    let interval = match range.max {
        Some(max) => format!("a number from {} to {max}", range.min),
        None if range.min == 0.0 => "a number of zero or more".to_owned(),
        None => format!("a number of at least {}", range.min),
    };

    if range.admits_zero {
        format!("0 or {interval}")
    } else {
        interval
    }
}

/// The custom property `name` holding `value`.
fn custom_value(
    check: ArgumentCheck,
    name: &str,
    value: &SdfPropertyValue,
) -> StdResult<SdfCustomValue, String> {
    if name.is_empty() {
        return Err("material property name must hold a character, not \"\"".to_owned());
    }

    let int = |number: i64| {
        check.expect(
            (-MOST_INT..=MOST_INT).contains(&number),
            name,
            "a number within 2^53 - 1",
            shown(value),
        )
    };
    let ints = |numbers: &[i64]| -> StdResult<SdfCustomValue, String> {
        numbers.iter().try_for_each(|number| int(*number))?;
        Ok(SdfCustomValue::IntVector(numbers.to_vec()))
    };

    Ok(match value {
        SdfPropertyValue::Bool(value) => SdfCustomValue::Bool(*value),

        SdfPropertyValue::Float(number) => SdfCustomValue::Float(*number),

        SdfPropertyValue::Int(number) => {
            int(*number)?;
            SdfCustomValue::Int(*number)
        }

        SdfPropertyValue::Json(value) => SdfCustomValue::Json(value.clone()),

        SdfPropertyValue::String(text) => SdfCustomValue::Text(text.clone()),

        SdfPropertyValue::Vec2Float(numbers) => SdfCustomValue::FloatVector(numbers.to_vec()),

        SdfPropertyValue::Vec3Float(numbers) => SdfCustomValue::FloatVector(numbers.to_vec()),

        SdfPropertyValue::Vec4Float(numbers) => SdfCustomValue::FloatVector(numbers.to_vec()),

        SdfPropertyValue::Vec2Int(numbers) => ints(numbers)?,

        SdfPropertyValue::Vec3Int(numbers) => ints(numbers)?,

        SdfPropertyValue::Vec4Int(numbers) => ints(numbers)?,
    })
}

/// `value` after its kind, such as `string "#FF0000"`.
fn kind_shown(value: &SdfPropertyValue) -> String {
    let kind = match value {
        SdfPropertyValue::Bool(_) => "bool",
        SdfPropertyValue::Float(_) => "float",
        SdfPropertyValue::Int(_) => "int",
        SdfPropertyValue::Json(_) => "json",
        SdfPropertyValue::String(_) => "string",
        SdfPropertyValue::Vec2Float(_) => "vec-2-float",
        SdfPropertyValue::Vec2Int(_) => "vec-2-int",
        SdfPropertyValue::Vec3Float(_) => "vec-3-float",
        SdfPropertyValue::Vec3Int(_) => "vec-3-int",
        SdfPropertyValue::Vec4Float(_) => "vec-4-float",
        SdfPropertyValue::Vec4Int(_) => "vec-4-int",
    };

    format!("{kind} {}", shown(value))
}

/// `value` as the TypeScript API writes it.
fn shown(value: &SdfPropertyValue) -> String {
    match value {
        SdfPropertyValue::Bool(value) => value.to_string(),
        SdfPropertyValue::Float(number) => number.to_string(),
        SdfPropertyValue::Int(number) => format!("int({number})"),
        SdfPropertyValue::Json(value) => format!("json({})", shown_json(value)),
        SdfPropertyValue::String(text) => format!("{text:?}"),
        SdfPropertyValue::Vec2Float(numbers) => ArgumentCheck::listed(numbers),
        SdfPropertyValue::Vec2Int(numbers) => format!("int({})", ArgumentCheck::listed(numbers)),
        SdfPropertyValue::Vec3Float(numbers) => ArgumentCheck::listed(numbers),
        SdfPropertyValue::Vec3Int(numbers) => format!("int({})", ArgumentCheck::listed(numbers)),
        SdfPropertyValue::Vec4Float(numbers) => ArgumentCheck::listed(numbers),
        SdfPropertyValue::Vec4Int(numbers) => format!("int({})", ArgumentCheck::listed(numbers)),
    }
}

/// `value` as JSON text.
fn shown_json(value: &SdfValue) -> String {
    match value {
        SdfValue::Array(values) => {
            let values: Vec<String> = values.iter().map(shown_json).collect();
            format!("[{}]", values.join(", "))
        }

        SdfValue::Bool(value) => value.to_string(),

        SdfValue::Null => "null".to_owned(),

        SdfValue::Number(number) => number.to_string(),

        SdfValue::Object(map) => {
            let entries: Vec<String> = map
                .entries()
                .iter()
                .map(|entry| format!("{:?}: {}", entry.key, shown_json(&entry.value)))
                .collect();
            format!("{{{}}}", entries.join(", "))
        }

        SdfValue::Text(text) => format!("{text:?}"),
    }
}

#[cfg(test)]
mod tests {
    use crate::operations::sdf_doc::{SdfCustomValue, material_properties};
    use sdfcore::{SdfProperty, SdfPropertyValue};
    use ty_math::{TyLinSrgbF64, TyLinSrgbaF64};

    /// The property `name` holding `value`.
    fn property(name: &str, value: SdfPropertyValue) -> SdfProperty {
        SdfProperty {
            name: name.to_owned(),
            value,
        }
    }

    /// The error the properties `properties` read.
    fn error(properties: &[SdfProperty]) -> String {
        material_properties(properties).unwrap_err()
    }

    #[test]
    fn a_property_left_out_takes_its_default_and_metallic_takes_zero() {
        let material = material_properties(&[]).unwrap();

        assert_eq!(material.base_color, TyLinSrgbaF64::new(1.0, 1.0, 1.0, 1.0));
        assert_eq!(material.emissive_color, TyLinSrgbF64::new(0.0, 0.0, 0.0));
        assert_eq!(
            [
                material.emissive_strength,
                material.ior,
                material.metallic,
                material.occlusion_strength,
                material.roughness,
                material.transmission,
            ],
            [1.0, 1.5, 0.0, 1.0, 1.0, 0.0]
        );
        assert!(material.custom.is_empty());
    }

    #[test]
    fn a_named_color_takes_its_vector_with_each_channel_from_zero_to_one() {
        let material = material_properties(&[
            property(
                "baseColor",
                SdfPropertyValue::Vec4Float([1.0, 0.0, 0.0, 0.5]),
            ),
            property(
                "emissiveColor",
                SdfPropertyValue::Vec3Float([0.0, 1.0, 0.0]),
            ),
        ])
        .unwrap();

        assert_eq!(material.base_color, TyLinSrgbaF64::new(1.0, 0.0, 0.0, 0.5));
        assert_eq!(material.emissive_color, TyLinSrgbF64::new(0.0, 1.0, 0.0));

        assert_eq!(
            error(&[property(
                "baseColor",
                SdfPropertyValue::Vec4Float([1.5, 0.0, 0.0, 1.0])
            )]),
            "material baseColor must be numbers from 0 to 1, not [1.5, 0, 0, 1]"
        );
    }

    #[test]
    fn a_named_color_takes_its_kind() {
        for (name, value, message) in [
            (
                "baseColor",
                SdfPropertyValue::String("#FF0000".to_owned()),
                "material baseColor must be a vec-4-float, not string \"#FF0000\"",
            ),
            (
                "baseColor",
                SdfPropertyValue::Vec3Float([1.0, 0.0, 0.0]),
                "material baseColor must be a vec-4-float, not vec-3-float [1, 0, 0]",
            ),
            (
                "emissiveColor",
                SdfPropertyValue::Vec4Float([1.0, 0.0, 0.0, 1.0]),
                "material emissiveColor must be a vec-3-float, not vec-4-float [1, 0, 0, 1]",
            ),
        ] {
            assert_eq!(error(&[property(name, value)]), message);
        }
    }

    #[test]
    fn a_named_number_falls_in_its_range() {
        for (name, value, message) in [
            (
                "metallic",
                1.5,
                "material metallic must be a number from 0 to 1, not 1.5",
            ),
            (
                "emissiveStrength",
                -1.0,
                "material emissiveStrength must be a number of zero or more, not -1",
            ),
            (
                "ior",
                0.5,
                "material ior must be 0 or a number of at least 1, not 0.5",
            ),
        ] {
            assert_eq!(
                error(&[property(name, SdfPropertyValue::Float(value))]),
                message
            );
        }

        assert_eq!(
            material_properties(&[property("ior", SdfPropertyValue::Float(0.0))])
                .unwrap()
                .ior,
            0.0
        );
        assert_eq!(
            error(&[property("roughness", SdfPropertyValue::Bool(true))]),
            "material roughness must be a number from 0 to 1, not true"
        );
    }

    #[test]
    fn a_custom_property_takes_the_kind_its_value_sets() {
        let material = material_properties(&[
            property("locked", SdfPropertyValue::Bool(true)),
            property("lootTier", SdfPropertyValue::Int(3)),
            property("offset", SdfPropertyValue::Vec2Float([0.5, 1.0])),
            property("rim", SdfPropertyValue::Vec3Float([1.0, 0.0, 0.0])),
            property("tag", SdfPropertyValue::String("chest".to_owned())),
            property("tint", SdfPropertyValue::Vec4Int([1, 2, 3, 4])),
        ])
        .unwrap();

        let kinds: Vec<(&str, String)> = material
            .custom
            .iter()
            .map(|(name, value)| (name.as_str(), value.kind()))
            .collect();
        assert_eq!(
            kinds,
            [
                ("locked", "bool".to_owned()),
                ("lootTier", "int".to_owned()),
                ("offset", "vec-2-float".to_owned()),
                ("rim", "vec-3-float".to_owned()),
                ("tag", "string".to_owned()),
                ("tint", "vec-4-int".to_owned()),
            ]
        );
        assert_eq!(material.custom["lootTier"], SdfCustomValue::Int(3));
    }

    #[test]
    fn a_custom_property_needs_a_name_and_a_kind() {
        assert_eq!(
            error(&[property("", SdfPropertyValue::Bool(true))]),
            "material property name must hold a character, not \"\""
        );
        assert_eq!(
            error(&[property("tier", SdfPropertyValue::Int(-(1 << 53)))]),
            "material tier must be a number within 2^53 - 1, not int(-9007199254740992)"
        );
        assert_eq!(
            error(&[property("tiers", SdfPropertyValue::Vec2Int([1, 1 << 53]))]),
            "material tiers must be a number within 2^53 - 1, not int([1, 9007199254740992])"
        );
    }
}
