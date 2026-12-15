use crate::{
    SkyconfigJsonFile, SkyconfigJsonLayer, SkyconfigJsonPalette, SkyconfigJsonSprite, hex_color,
    validation::{Error, Result},
};
use std::path::Path;

/// Checks `file` against the format's rules for references and ranges, and
/// fails on the first finding:
///
/// 1. the version is [`SkyconfigJsonFile::VERSION`]
/// 2. each index a sky or name holds lies within its table, and each name is
///    not empty
/// 3. each path is relative and not empty, and each color is `#RRGGBB`
/// 4. each number lies in the range its field's documentation gives
/// 5. each sky has at most one sun
///
/// The images go unread here.
pub fn validate_skyconfig_json_file(file: &SkyconfigJsonFile) -> Result<()> {
    if file.version != SkyconfigJsonFile::VERSION {
        return invalid(format!(
            "version {} is not {}, the only version this reader knows",
            file.version,
            SkyconfigJsonFile::VERSION
        ));
    }

    let state = &file.main.runtime_state;

    let within = |what: &str, table: &str, index: usize, length: usize| {
        if index < length {
            Ok(())
        } else {
            invalid(format!(
                "{what} names {table} {index}, and the document holds {length}"
            ))
        }
    };

    for (index, sky) in state.skies.iter().enumerate() {
        let what = format!("sky {index}");
        within(&what, "base", sky.base, state.bases.len())?;

        for &layer in &sky.layers {
            within(&what, "layer", layer, state.layers.len())?;
        }

        for placed in &sky.sprites {
            within(&what, "sprite", placed.sprite, state.sprites.len())?;
        }

        let suns = sky.sprites.iter().filter(|placed| placed.sun).count();

        if suns > 1 {
            return invalid(format!("{what} has {suns} suns, and a sky has at most one"));
        }
    }

    let names = [
        ("sky", &state.names.skies, state.skies.len()),
        ("sprite", &state.names.sprites, state.sprites.len()),
    ];

    for (table, names, length) in names {
        for (name, &index) in names {
            if name.is_empty() {
                return invalid(format!("an empty name names {table} {index}"));
            }

            within(&format!("the name `{name}`"), table, index, length)?;
        }
    }

    for (index, base) in state.bases.iter().enumerate() {
        let what = format!("base {index}");

        if base.stops.is_empty() {
            return invalid(format!("{what} has no stops"));
        }

        for stop in &base.stops {
            between(&what, "stop", stop.at, -90.0, 90.0)?;
            color(&what, &stop.color)?;
        }

        color(&what, &base.haze.color)?;
        above(&what, "haze height", base.haze.height, 0.0)?;
        between(&what, "haze strength", base.haze.strength, 0.0, 1.0)?;

        if let Some(panorama) = &base.panorama {
            path(&what, &panorama.path)?;
            between(&what, "panorama turn", panorama.turn, -360.0, 360.0)?;
            between(&what, "panorama cap", panorama.cap, 0.0, 90.0)?;
        }
    }

    for (index, layer) in state.layers.iter().enumerate() {
        let what = format!("layer {index}");

        match layer {
            SkyconfigJsonLayer::Sheet {
                cover,
                softness,
                billow,
                detail,
                size,
                tones,
                lit,
                shadow,
                dark,
                haze,
                ..
            } => {
                between(&what, "cover", *cover, 0.0, 1.0)?;
                above(&what, "softness", *softness, 0.0)?;
                between(&what, "billow", *billow, 0.0, 8.0)?;

                if !(1..=5).contains(detail) {
                    return invalid(format!("{what}'s detail {detail} is not 1 to 5"));
                }

                clouds(&what, *size, *tones, lit, shadow, *dark, *haze)?;
            }

            SkyconfigJsonLayer::Cumulus {
                lowest,
                highest,
                size,
                tones,
                lit,
                shadow,
                dark,
                haze,
                ..
            } => {
                between(&what, "lowest", *lowest, -89.0, 89.0)?;
                between(&what, "highest", *highest, *lowest, 89.0)?;
                clouds(&what, *size, *tones, lit, shadow, *dark, *haze)?;
            }

            SkyconfigJsonLayer::Stars {
                share,
                lowest,
                colors,
                ..
            } => {
                between(&what, "share", *share, 0.0, 1.0)?;
                between(&what, "lowest", *lowest, -90.0, 90.0)?;

                for each in colors {
                    color(&what, each)?;
                }
            }
        }
    }

    for (index, sprite) in state.sprites.iter().enumerate() {
        let what = format!("sprite {index}");

        match sprite {
            SkyconfigJsonSprite::Disc { side, colors }
            | SkyconfigJsonSprite::Moon { side, colors, .. } => {
                if *side == 0 {
                    return invalid(format!("{what} is 0 pixels across"));
                }

                for each in colors {
                    color(&what, each)?;
                }
            }

            SkyconfigJsonSprite::Image { path: image } => path(&what, image)?,
        }

        if let SkyconfigJsonSprite::Moon { phase, .. } = sprite
            && !(0.0..1.0).contains(phase)
        {
            return invalid(format!(
                "{what}'s phase {phase} is not 0 or more and below 1"
            ));
        }
    }

    for (index, sky) in state.skies.iter().enumerate() {
        let what = format!("sky {index}");

        if !sky.face.is_power_of_two() {
            return invalid(format!(
                "{what}'s faces are {} pixels wide, not a power of two",
                sky.face
            ));
        }

        between(&what, "light azimuth", sky.light.azimuth, -360.0, 360.0)?;
        between(&what, "light elevation", sky.light.elevation, -90.0, 90.0)?;
        color(&what, &sky.light.color)?;

        for placed in &sky.sprites {
            between(&what, "sprite azimuth", placed.azimuth, -360.0, 360.0)?;
            between(&what, "sprite elevation", placed.elevation, -90.0, 90.0)?;
        }

        match &sky.palette {
            SkyconfigJsonPalette::Fit { count } if *count == 0 => {
                return invalid(format!("{what}'s palette fits 0 colors"));
            }

            SkyconfigJsonPalette::Fit { .. } => {}

            SkyconfigJsonPalette::Fixed { colors } => {
                if colors.is_empty() {
                    return invalid(format!("{what}'s palette has no colors"));
                }

                for each in colors {
                    color(&what, each)?;
                }
            }
        }

        between(&what, "dither", sky.dither, 0.0, 1.0)?;

        if !(sky.strength.is_finite() && sky.strength >= 0.0) {
            return invalid(format!(
                "{what}'s strength {} is not finite and zero or more",
                sky.strength
            ));
        }
    }

    Ok(())
}

/// Checks the settings sheets and cumulus share.
fn clouds(
    what: &str,
    size: f64,
    tones: u32,
    lit: &str,
    shadow: &str,
    dark: f64,
    haze: f64,
) -> Result<()> {
    above(what, "size", size, 0.0)?;

    if tones < 2 {
        return invalid(format!("{what} has {tones} tones, not 2 or more"));
    }

    color(what, lit)?;
    color(what, shadow)?;
    between(what, "dark", dark, 0.0, 1.0)?;
    above(what, "haze", haze, 1.0)
}

/// Checks that `value` is finite and from `low` to `high`.
fn between(what: &str, field: &str, value: f64, low: f64, high: f64) -> Result<()> {
    if (low..=high).contains(&value) {
        Ok(())
    } else {
        invalid(format!("{what}'s {field} {value} is not {low} to {high}"))
    }
}

/// Checks that `value` is finite and above `low`.
fn above(what: &str, field: &str, value: f64, low: f64) -> Result<()> {
    if value.is_finite() && value > low {
        Ok(())
    } else {
        invalid(format!(
            "{what}'s {field} {value} is not finite and above {low}"
        ))
    }
}

/// Checks that `text` is a color as `#RRGGBB`.
fn color(what: &str, text: &str) -> Result<()> {
    if hex_color(text).is_some() {
        Ok(())
    } else {
        invalid(format!("{what}'s color `{text}` is not #RRGGBB"))
    }
}

/// Checks that `text` is a relative path that is not empty.
fn path(what: &str, text: &str) -> Result<()> {
    if text.is_empty() || Path::new(text).is_absolute() {
        invalid(format!("{what}'s path `{text}` is not a relative path"))
    } else {
        Ok(())
    }
}

fn invalid(message: String) -> Result<()> {
    Err(Error::Invalid(message))
}

#[cfg(all(test, feature = "serde"))]
mod tests {
    use crate::{
        SkyconfigJsonFile, SkyconfigJsonLayer, SkyconfigJsonPalette, SkyconfigJsonSprite,
        validation::{Error, validate_skyconfig_json_file},
    };
    use serde_json::json;

    /// A valid recipe: one sky over a base, with a sheet, stars, and a sun.
    fn file() -> SkyconfigJsonFile {
        serde_json::from_value(json!({
            "version": 1,
            "main": { "runtimeState": {
                "bases": [{
                    "stops": [{ "at": -90, "color": "#1e2b25" }, { "at": 90, "color": "#2b5fae" }],
                    "haze": { "color": "#b5ccd3", "height": 5, "strength": 0.55 },
                    "panorama": { "path": "noon.png", "turn": 0, "cap": 90 }
                }],
                "layers": [
                    { "kind": "sheet", "cover": 0.36, "softness": 0.05, "billow": 1.6, "detail": 5, "size": 0.8, "tones": 2, "smoothing": 1, "lit": "#e3ecf7", "shadow": "#b5c9e1", "dark": 0.1, "haze": 9, "seed": 31 },
                    { "kind": "stars", "share": 0.006, "lowest": 3, "colors": ["#ffffff", "#b9c9ff"], "seed": 5 }
                ],
                "sprites": [{ "kind": "moon", "side": 9, "colors": ["#fffdf0", "#ffe9c8", "#f4c784"], "phase": 0.3 }],
                "skies": [{
                    "face": 128,
                    "base": 0,
                    "layers": [1, 0],
                    "light": { "azimuth": 50, "elevation": 40, "color": "#fffdf0" },
                    "sprites": [{ "sprite": 0, "azimuth": 50, "elevation": 40 }],
                    "palette": { "kind": "fit", "count": 48 },
                    "dither": 0.6,
                    "strays": true,
                    "strength": 1
                }],
                "names": { "skies": { "noon": 0 }, "sprites": { "sun": 0 } }
            } }
        }))
        .unwrap()
    }

    /// The message validating `file` after `change` fails with.
    fn finding(change: impl FnOnce(&mut SkyconfigJsonFile)) -> String {
        let mut file = file();
        change(&mut file);

        match validate_skyconfig_json_file(&file) {
            Err(Error::Invalid(message)) => message,
            Ok(()) => panic!("the document passed"),
        }
    }

    #[test]
    fn a_valid_recipe_passes() {
        assert_eq!(validate_skyconfig_json_file(&file()), Ok(()));
    }

    #[test]
    fn each_broken_rule_names_its_entry() {
        assert!(finding(|file| file.version = 2).starts_with("version 2"));
        assert_eq!(
            finding(|file| file.main.runtime_state.skies[0].layers.push(2)),
            "sky 0 names layer 2, and the document holds 2"
        );
        assert_eq!(
            finding(|file| {
                file.main
                    .runtime_state
                    .names
                    .sprites
                    .insert("moon".to_owned(), 1);
            }),
            "the name `moon` names sprite 1, and the document holds 1"
        );
        assert_eq!(
            finding(|file| file.main.runtime_state.bases[0].stops[1].at = 91.0),
            "base 0's stop 91 is not -90 to 90"
        );
        assert_eq!(
            finding(|file| file.main.runtime_state.bases[0].haze.color = "#b5ccd".to_owned()),
            "base 0's color `#b5ccd` is not #RRGGBB"
        );
        assert_eq!(
            finding(|file| {
                file.main.runtime_state.bases[0]
                    .panorama
                    .as_mut()
                    .unwrap()
                    .path = "/noon.png".to_owned();
            }),
            "base 0's path `/noon.png` is not a relative path"
        );
        assert_eq!(
            finding(|file| {
                if let SkyconfigJsonLayer::Sheet { tones, .. } =
                    &mut file.main.runtime_state.layers[0]
                {
                    *tones = 1;
                }
            }),
            "layer 0 has 1 tones, not 2 or more"
        );
        assert_eq!(
            finding(|file| {
                if let SkyconfigJsonLayer::Sheet { haze, .. } =
                    &mut file.main.runtime_state.layers[0]
                {
                    *haze = 1.0;
                }
            }),
            "layer 0's haze 1 is not finite and above 1"
        );
        assert_eq!(
            finding(|file| {
                if let SkyconfigJsonSprite::Moon { phase, .. } =
                    &mut file.main.runtime_state.sprites[0]
                {
                    *phase = 1.0;
                }
            }),
            "sprite 0's phase 1 is not 0 or more and below 1"
        );
        assert_eq!(
            finding(|file| file.main.runtime_state.skies[0].face = 96),
            "sky 0's faces are 96 pixels wide, not a power of two"
        );
        assert_eq!(
            finding(|file| {
                file.main.runtime_state.skies[0].palette =
                    SkyconfigJsonPalette::Fixed { colors: vec![] };
            }),
            "sky 0's palette has no colors"
        );
        assert_eq!(
            finding(|file| file.main.runtime_state.skies[0].dither = f64::NAN),
            "sky 0's dither NaN is not 0 to 1"
        );
    }
}
