use crate::operations::sdf_doc::{SdfCustomValue, SdfMaterialProperties, shade_properties};
use sdfcore::{SdfInterpolation, SdfShades};
use std::result::Result as StdResult;
use ty_math::{TyLinSrgbF64, TyLinSrgbaF64};
use voxcore::{
    VoxPaletteTrackValues,
    material::{BASE_COLOR, EMISSIVE_COLOR},
};

/// The voxj `values` of a track on `property` of a base holding `base`, as
/// the shade at `index` of `shades` takes them. Over the color `shades` steps,
/// each key takes that shade of its color, and any other property keeps the
/// base's keys. Errors when `shades` cannot step a key's color.
pub fn shade_track_values(
    property: &str,
    interpolation: SdfInterpolation,
    values: &VoxPaletteTrackValues,
    base: &SdfMaterialProperties,
    shades: &SdfShades,
    index: u32,
) -> StdResult<VoxPaletteTrackValues, String> {
    if property != shades.color {
        return Ok(values.clone());
    }

    assert!(
        interpolation != SdfInterpolation::CubicSpline,
        "check_model checked that a track over a shaded color never blends cubically"
    );

    let step = |color: &[f64]| {
        shade_properties(&with_color(base, property, color), shades, index)
            .map(|shade| color_of(&shade, property))
    };

    Ok(match values {
        VoxPaletteTrackValues::Vec3Float(colors) => {
            VoxPaletteTrackValues::Vec3Float(shaded(colors, step)?)
        }

        VoxPaletteTrackValues::Vec4Float(colors) => {
            VoxPaletteTrackValues::Vec4Float(shaded(colors, step)?)
        }

        _ => unreachable!("sdfcore checks that shades step a vec-3-float or a vec-4-float"),
    })
}

/// Each of `colors` as `step` shades it.
fn shaded<const N: usize>(
    colors: &[[f64; N]],
    step: impl Fn(&[f64]) -> StdResult<Vec<f64>, String>,
) -> StdResult<Vec<[f64; N]>, String> {
    colors
        .iter()
        .enumerate()
        .map(|(key, color)| {
            let shade = step(color).map_err(|message| format!("values[{key}]: {message}"))?;
            Ok(shade
                .try_into()
                .expect("a shade keeps its color's channels"))
        })
        .collect()
}

/// `base` with its color `name` holding `color`.
fn with_color(base: &SdfMaterialProperties, name: &str, color: &[f64]) -> SdfMaterialProperties {
    let mut material = base.clone();

    match name {
        BASE_COLOR => {
            material.base_color = TyLinSrgbaF64::new(color[0], color[1], color[2], color[3])
        }

        EMISSIVE_COLOR => material.emissive_color = TyLinSrgbF64::new(color[0], color[1], color[2]),

        _ => {
            material
                .custom
                .insert(name.to_owned(), SdfCustomValue::FloatVector(color.to_vec()));
        }
    }

    material
}

/// The channels of the color `name` in `material`.
fn color_of(material: &SdfMaterialProperties, name: &str) -> Vec<f64> {
    match name {
        BASE_COLOR => <[f64; 4]>::from(material.base_color).to_vec(),

        EMISSIVE_COLOR => <[f64; 3]>::from(material.emissive_color).to_vec(),

        _ => match &material.custom[name] {
            SdfCustomValue::FloatVector(color) => color.clone(),
            _ => unreachable!("sdfcore checks that shades step a vec-3-float or a vec-4-float"),
        },
    }
}

#[cfg(test)]
mod tests {
    use crate::operations::sdf_doc::{material_properties, shade_track_values};
    use branded_id::U32Id;
    use sdfcore::{SdfInterpolation, SdfProperty, SdfPropertyValue, SdfShades};
    use std::num::NonZeroU32;
    use voxcore::VoxPaletteTrackValues;

    #[test]
    fn a_shade_steps_each_key_of_the_color_its_shades_step_and_keeps_the_rest() {
        let base = material_properties(&[SdfProperty {
            name: "rim".to_owned(),
            value: SdfPropertyValue::Vec3Float([0.5, 0.5, 0.5]),
        }])
        .unwrap();
        let rim = SdfShades {
            base_id: U32Id::from_u32(0),
            color: "rim".to_owned(),
            count: NonZeroU32::new(3).unwrap(),
            spread: 0.08,
        };
        let shade = |property: &str, keys: VoxPaletteTrackValues| {
            shade_track_values(property, SdfInterpolation::Step, &keys, &base, &rim, 0)
        };

        let base_keys = VoxPaletteTrackValues::Vec4Float(vec![[0.5, 0.5, 0.5, 1.0]]);
        assert_eq!(shade("baseColor", base_keys.clone()), Ok(base_keys));

        let Ok(VoxPaletteTrackValues::Vec3Float(darkest)) = shade(
            "rim",
            VoxPaletteTrackValues::Vec3Float(vec![[0.5, 0.5, 0.5]]),
        ) else {
            panic!("a rim track holds colors");
        };
        assert!(darkest[0].iter().all(|channel| *channel < 0.5));

        assert_eq!(
            shade(
                "rim",
                VoxPaletteTrackValues::Vec3Float(vec![[0.5, 0.5, 0.5], [1.5, 0.5, 0.5]])
            )
            .unwrap_err(),
            "values[1]: shades color rim must be numbers from 0 to 1, not [1.5, 0.5, 0.5]"
        );
    }
}
