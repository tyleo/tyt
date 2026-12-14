use crate::operations::sdf_doc::{ArgumentCheck, SdfCustomValue, SdfMaterialProperties};
use sdfcore::SdfShades;
use std::result::Result as StdResult;
use ty_math::{TyLinSrgbF64, TyLinSrgbaF64};
use voxcore::material::{BASE_COLOR, EMISSIVE_COLOR};

/// The shade at `index` of `shades`, whose base material holds `base`. The
/// shade steps the color `shades` names and keeps every other property.
pub fn shade_properties(
    base: &SdfMaterialProperties,
    shades: &SdfShades,
    index: u32,
) -> StdResult<SdfMaterialProperties, String> {
    let mut shade = base.clone();
    let rgba = |color: TyLinSrgbaF64| -> StdResult<TyLinSrgbaF64, String> {
        let [red, green, blue] = shade_rgb([color.red, color.green, color.blue], shades, index)?;
        Ok(TyLinSrgbaF64::new(red, green, blue, color.alpha))
    };
    let rgb = |color: TyLinSrgbF64| -> StdResult<TyLinSrgbF64, String> {
        let [red, green, blue] = shade_rgb(color.into(), shades, index)?;
        Ok(TyLinSrgbF64::new(red, green, blue))
    };

    match shades.color.as_str() {
        BASE_COLOR => shade.base_color = rgba(shade.base_color)?,

        EMISSIVE_COLOR => shade.emissive_color = rgb(shade.emissive_color)?,

        name => {
            let SdfCustomValue::FloatVector(channels) = shade
                .custom
                .get_mut(name)
                .expect("sdfcore checks that the base sets the color")
            else {
                unreachable!("sdfcore checks that the color holds a vec-3-float or a vec-4-float");
            };

            ArgumentCheck::new("shades").expect(
                channels.iter().all(|channel| (0.0..=1.0).contains(channel)),
                &format!("color {name}"),
                "numbers from 0 to 1",
                ArgumentCheck::listed(channels),
            )?;

            let rgb = shade_rgb([channels[0], channels[1], channels[2]], shades, index)?;
            channels[..3].copy_from_slice(&rgb);
        }
    }

    Ok(shade)
}

/// The linear sRGB color `rgb` stepped to the shade at `index` of `shades`. A
/// darker shade mixes it with black in linear light, and a lighter one keeps
/// its Oklab hue and chroma.
fn shade_rgb(rgb: [f64; 3], shades: &SdfShades, index: u32) -> StdResult<[f64; 3], String> {
    let spread = shades.spread;
    let step = shade_step(rgb, shades.count.get(), spread, index);

    if step == 0.0 {
        return Ok(rgb);
    }

    let lightness = oklab(rgb)[0];
    let target = lightness + step;

    if target < 0.0 {
        return Err(format!(
            "{}. {}",
            ArgumentCheck::new("shades").fail(
                &format!("shade {index}"),
                "between black and white",
                format!("a lightness of {target}"),
            ),
            spread_room(rgb, shades.count.get())
        ));
    }

    Ok(if step < 0.0 {
        toward_black(rgb, lightness, target)
    } else {
        lightened(rgb, target).expect("the run steps down until its lighter shades fit")
    })
}

/// The lightness step from `rgb` to the shade at `index` of `count` shades
/// `spread` apart. The run moves down by whole steps, which keeps `rgb` in an
/// odd run.
fn shade_step(rgb: [f64; 3], count: u32, spread: f64, index: u32) -> f64 {
    let count = f64::from(count);
    let lightness = oklab(rgb)[0];
    let centered = |index: f64| (index - (count - 1.0) / 2.0) * spread;
    let lightest = |down: f64| centered(count - 1.0) - down * spread;
    let mut down = 0.0;

    while lightest(down) > 0.0 && !lighter_fits(rgb, lightness + lightest(down)) {
        down += 1.0;
    }

    centered(f64::from(index)) - down * spread
}

/// Whether linear sRGB holds `rgb`'s hue and chroma at the Oklab lightness
/// `target`.
fn lighter_fits(rgb: [f64; 3], target: f64) -> bool {
    target <= 1.0 && lightened(rgb, target).is_ok()
}

/// The sentence giving the largest spread at which all `count` shades of `rgb`
/// take a color, rounded down to three decimals.
fn spread_room(rgb: [f64; 3], count: u32) -> String {
    let lightness = oklab(rgb)[0];
    let fits = |spread: f64| {
        (0..count).all(|index| lightness + shade_step(rgb, count, spread, index) >= 0.0)
    };

    // The outermost of two or more shades sits at least half the spread from
    // the base, so a spread past 2 never fits.
    let largest = (bisect(2.0, fits) * 1000.0).floor() / 1000.0;

    if largest == 0.0 {
        format!("This base leaves no room for {count} shades")
    } else {
        format!("This base takes a spread of at most {largest} at count {count}")
    }
}

/// The linear sRGB color `rgb` of Oklab lightness `lightness` scaled toward
/// black to the lightness `target`. Scaling a linear color by `k` scales its
/// Oklab coordinates by the cube root of `k`.
fn toward_black(rgb: [f64; 3], lightness: f64, target: f64) -> [f64; 3] {
    let scale = (target / lightness).powi(3);
    rgb.map(|component| component * scale)
}

/// The linear sRGB color at the Oklab lightness `target` with the hue and
/// chroma of `rgb`, or else the largest share of the chroma linear sRGB holds
/// there.
fn lightened(rgb: [f64; 3], target: f64) -> StdResult<[f64; 3], f64> {
    let [_, a, b] = oklab(rgb);
    let at = |share: f64| lin_srgb([target, a * share, b * share]);
    let fits = |color: [f64; 3]| {
        color
            .iter()
            .all(|component| (0.0..=1.0).contains(component))
    };

    if fits(at(1.0)) {
        return Ok(at(1.0));
    }

    let low = bisect(1.0, |share| fits(at(share)));

    // A gray's chroma and its color's stray past 1 come from float error.
    if (1.0 - low) * a.hypot(b) < 1e-6 {
        return Ok(at(low).map(|component| component.clamp(0.0, 1.0)));
    }

    Err(low)
}

/// The largest value from 0 to `high` that `fits`, found by 64 halvings, where
/// `fits` holds below some value and fails above it.
fn bisect(high: f64, fits: impl Fn(f64) -> bool) -> f64 {
    let (mut low, mut high) = (0.0, high);

    for _ in 0..64 {
        let middle = (low + high) / 2.0;

        if fits(middle) {
            low = middle;
        } else {
            high = middle;
        }
    }

    low
}

/// The linear sRGB color `rgb` in Oklab, by Bjorn Ottosson's matrices.
fn oklab([r, g, b]: [f64; 3]) -> [f64; 3] {
    let l = (0.412_221_470_8 * r + 0.536_332_536_3 * g + 0.051_445_992_9 * b).cbrt();
    let m = (0.211_903_498_2 * r + 0.680_699_545_1 * g + 0.107_396_956_6 * b).cbrt();
    let s = (0.088_302_461_9 * r + 0.281_718_837_6 * g + 0.629_978_700_5 * b).cbrt();

    [
        0.210_454_255_3 * l + 0.793_617_785_0 * m - 0.004_072_046_8 * s,
        1.977_998_495_1 * l - 2.428_592_205_0 * m + 0.450_593_709_9 * s,
        0.025_904_037_1 * l + 0.782_771_766_2 * m - 0.808_675_766_0 * s,
    ]
}

/// The Oklab color `lab` in linear sRGB, by Bjorn Ottosson's matrices.
fn lin_srgb([lightness, a, b]: [f64; 3]) -> [f64; 3] {
    let l = (lightness + 0.396_337_777_4 * a + 0.215_803_757_3 * b).powi(3);
    let m = (lightness - 0.105_561_345_8 * a - 0.063_854_172_8 * b).powi(3);
    let s = (lightness - 0.089_484_177_5 * a - 1.291_485_548_0 * b).powi(3);

    [
        4.076_741_662_1 * l - 3.307_711_591_3 * m + 0.230_969_929_2 * s,
        -1.268_438_004_6 * l + 2.609_757_401_1 * m - 0.341_319_396_5 * s,
        -0.004_196_086_3 * l - 0.703_418_614_7 * m + 1.707_614_701_0 * s,
    ]
}

#[cfg(test)]
mod tests {
    use crate::operations::sdf_doc::{
        SdfCustomValue, SdfMaterialProperties, material_properties,
        sdf_doc_voxelize::internal::shade_properties::{lin_srgb, oklab},
        shade_properties,
    };
    use branded_id::U32Id;
    use sdfcore::{SdfProperty, SdfPropertyValue, SdfShades};
    use std::num::NonZeroU32;
    use ty_math::{TyHexColor, TySrgbaU8};
    use voxcore::color::lin_srgba_f64_from_srgba_u8;

    /// A `shades` call of `count` shades `spread` apart.
    fn shades(count: u32, spread: f64) -> SdfShades {
        SdfShades {
            base_id: U32Id::from_u32(0),
            color: "baseColor".to_owned(),
            count: NonZeroU32::new(count).unwrap(),
            spread,
        }
    }

    /// The linear channels of the hex color `color`.
    fn linear(color: &str) -> [f64; 4] {
        lin_srgba_f64_from_srgba_u8(TySrgbaU8::parse_hex(color).unwrap()).into()
    }

    /// The material of the base color `color`.
    fn base(color: &str) -> SdfMaterialProperties {
        material_properties(&[SdfProperty {
            name: "baseColor".to_owned(),
            value: SdfPropertyValue::Vec4Float(linear(color)),
        }])
        .unwrap()
    }

    /// The Oklab lightness of the shade at `index` of `call` over `color`.
    fn lightness(color: &str, call: &SdfShades, index: u32) -> f64 {
        let shade = shade_properties(&base(color), call, index)
            .unwrap()
            .base_color;
        oklab([shade.red, shade.green, shade.blue])[0]
    }

    #[test]
    fn oklab_round_trips_and_reads_white_as_full_lightness() {
        let white = oklab([1.0, 1.0, 1.0]);
        assert!((white[0] - 1.0).abs() < 1e-6 && white[1].abs() < 1e-6);

        let color = [0.2, 0.5, 0.7];
        let back = lin_srgb(oklab(color));
        for (component, expected) in back.iter().zip(color) {
            assert!((component - expected).abs() < 1e-6);
        }
    }

    #[test]
    fn the_shades_step_lightness_around_the_original_in_the_middle() {
        let call = shades(3, 0.05);
        let middle = lightness("#8A5A2B", &call, 1);

        assert!((lightness("#8A5A2B", &call, 0) - (middle - 0.05)).abs() < 1e-6);
        assert!((lightness("#8A5A2B", &call, 2) - (middle + 0.05)).abs() < 1e-6);

        let even = shades(2, 0.1);
        assert!((lightness("#8A5A2B", &even, 1) - (middle + 0.05)).abs() < 1e-6);
    }

    #[test]
    fn the_middle_shade_keeps_the_base_and_every_other_property_carries_over() {
        let base = material_properties(&[
            SdfProperty {
                name: "baseColor".to_owned(),
                value: SdfPropertyValue::Vec4Float([0.25, 0.1, 0.025, 0.5]),
            },
            SdfProperty {
                name: "roughness".to_owned(),
                value: SdfPropertyValue::Float(0.25),
            },
        ])
        .unwrap();

        assert_eq!(shade_properties(&base, &shades(3, 0.05), 1).unwrap(), base);

        let darker = shade_properties(&base, &shades(3, 0.01), 0).unwrap();
        assert_eq!(darker.base_color.alpha, base.base_color.alpha);
        assert_eq!(darker.roughness, 0.25);
    }

    #[test]
    fn shades_step_the_color_their_entry_names() {
        let base = material_properties(&[
            SdfProperty {
                name: "emissiveColor".to_owned(),
                value: SdfPropertyValue::Vec3Float([0.5, 0.1, 0.02]),
            },
            SdfProperty {
                name: "rim".to_owned(),
                value: SdfPropertyValue::Vec4Float([0.5, 0.1, 0.02, 0.5]),
            },
            SdfProperty {
                name: "hot".to_owned(),
                value: SdfPropertyValue::Vec3Float([2.0, 0.1, 0.02]),
            },
        ])
        .unwrap();
        let darkest = |color: &str| {
            let call = SdfShades {
                color: color.to_owned(),
                ..shades(3, 0.05)
            };
            shade_properties(&base, &call, 0)
        };

        let emissive = darkest("emissiveColor").unwrap();
        assert_eq!(emissive.base_color, base.base_color);
        assert_ne!(emissive.emissive_color, base.emissive_color);

        let shaded = emissive.emissive_color;
        assert_eq!(
            darkest("rim").unwrap().custom["rim"],
            SdfCustomValue::FloatVector(vec![shaded.red, shaded.green, shaded.blue, 0.5])
        );

        assert_eq!(
            darkest("hot").unwrap_err(),
            "shades color hot must be numbers from 0 to 1, not [2, 0.1, 0.02]"
        );
    }

    #[test]
    fn a_saturated_base_keeps_every_shade_in_gamut() {
        for color in ["#E6C68A", "#8B0000", "#B05A1A"] {
            let call = shades(3, 0.05);
            let middle = lightness(color, &call, 1);

            for index in 0..3 {
                let expected = middle + (f64::from(index) - 1.0) * 0.05;
                assert!((lightness(color, &call, index) - expected).abs() < 1e-6);

                let shade = shade_properties(&base(color), &call, index)
                    .unwrap()
                    .base_color;
                for component in [shade.red, shade.green, shade.blue] {
                    assert!((0.0..=1.0).contains(&component), "{color} shade {index}");
                }
            }
        }
    }

    #[test]
    fn a_lighter_shade_keeps_the_hue_and_the_chroma() {
        let chroma_and_hue = |[_, a, b]: [f64; 3]| (a.hypot(b), b.atan2(a));
        let call = shades(3, 0.05);

        for color in ["#C9A227", "#8A5A2B", "#2E6B30"] {
            let base_color = base(color).base_color;
            let (chroma, hue) =
                chroma_and_hue(oklab([base_color.red, base_color.green, base_color.blue]));

            let shade = shade_properties(&base(color), &call, 2).unwrap().base_color;
            let (shade_chroma, shade_hue) =
                chroma_and_hue(oklab([shade.red, shade.green, shade.blue]));

            assert!((shade_hue - hue).abs() < 1e-6, "{color}");
            assert!((shade_chroma - chroma).abs() < 1e-6, "{color}");
        }
    }

    #[test]
    fn a_base_too_light_to_step_up_steps_its_run_down_whole_steps() {
        let call = shades(3, 0.05);

        for color in ["#FEFDFC", "#FFE496", "#FFFFFF"] {
            let top = lightness(color, &call, 2);
            assert_eq!(
                shade_properties(&base(color), &call, 2).unwrap(),
                base(color),
                "{color}"
            );
            assert!(
                (lightness(color, &call, 1) - (top - 0.05)).abs() < 1e-6,
                "{color}"
            );
            assert!(
                (lightness(color, &call, 0) - (top - 0.1)).abs() < 1e-6,
                "{color}"
            );
        }

        // The run steps down only as many whole steps as its lightest shade needs.
        let five = shades(5, 0.08);
        let middle = lightness("#D9B04E", &shades(1, 0.05), 0);
        assert!((lightness("#D9B04E", &five, 3) - middle).abs() < 1e-6);
        assert!((lightness("#D9B04E", &five, 4) - (middle + 0.08)).abs() < 1e-6);
    }

    #[test]
    fn a_shade_past_black_errors_with_the_largest_spread_that_fits() {
        let cases = [
            (
                "#202020",
                3,
                0.3,
                "takes a spread of at most 0.243 at count 3",
            ),
            ("#000000", 3, 0.05, "leaves no room for 3 shades"),
        ];

        for (color, count, spread, room) in cases {
            let error = shade_properties(&base(color), &shades(count, spread), 0).unwrap_err();
            assert!(
                error.starts_with(
                    "shades shade 0 must be between black and white, not a lightness of -"
                ),
                "{error}"
            );
            assert!(error.ends_with(&format!(". This base {room}")), "{error}");
        }

        for index in 0..3 {
            assert!(shade_properties(&base("#202020"), &shades(3, 0.243), index).is_ok());
        }
    }
}
