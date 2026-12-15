use crate::{
    Cumulus, CumulusPlacement, Error, Lab, Panorama, Result, Sheet, SkyGrid, SkygenBackgroundKind,
    SkygenImage, SkygenPlacement, SkygenSky, SkygenSprite, Srgb, Vector, paint_sprite, pixelate,
    render_base, supersample,
};
use sky_json::{SkyconfigJsonFile, SkyconfigJsonLayer, validation::validate_skyconfig_json_file};
use std::{collections::BTreeSet, result::Result as StdResult};

/// Generates the sky called `sky` in the recipe `file` on a background of
/// `kind`.
/// `image` reads each image the recipe references, by its path in the
/// recipe.
///
/// Errors if the recipe fails validation or has no such sky, if an image
/// fails to read, or if a panorama or hand-drawn sprite has the wrong shape.
pub fn generate_sky(
    file: &SkyconfigJsonFile,
    sky: &str,
    kind: SkygenBackgroundKind,
    image: impl Fn(&str) -> StdResult<SkygenImage, String>,
) -> Result<SkygenSky> {
    validate_skyconfig_json_file(file).map_err(Error::Invalid)?;

    let state = &file.main.runtime_state;
    let &index = state.names.skies.get(sky).ok_or_else(|| Error::NoSky {
        sky: sky.to_owned(),
        names: state.names.skies.keys().cloned().collect(),
    })?;
    let recipe = &state.skies[index];
    let face_width = recipe.face as usize;
    let grid = SkyGrid::new(kind, face_width);
    let base = &state.bases[recipe.base];
    let light = direction(recipe.light.azimuth, recipe.light.elevation);

    let mut sprites: Vec<SkygenSprite> = Vec::new();
    let mut placements = Vec::with_capacity(recipe.sprites.len());
    let mut clear_of = Vec::with_capacity(recipe.sprites.len());

    for placed in &recipe.sprites {
        let at = match sprites
            .iter()
            .position(|sprite| sprite.sprite == placed.sprite)
        {
            Some(at) => at,

            None => {
                let painted = paint_sprite(&state.sprites[placed.sprite], &image)?;
                let width = 2.0 * libm::atan(f64::from(painted.width) / f64::from(recipe.face));
                sprites.push(SkygenSprite {
                    sprite: placed.sprite,
                    image: painted,
                    width: width.to_degrees(),
                });
                sprites.len() - 1
            }
        };

        placements.push(SkygenPlacement {
            sprite: at,
            rotation: rotation(placed.azimuth, placed.elevation),
            sun: placed.sun,
        });

        let side = f64::from(sprites[at].image.width);
        clear_of.push((
            direction(placed.azimuth, placed.elevation),
            (side / 2.0 + 1.0) * 2.0 / f64::from(recipe.face),
        ));
    }

    let panorama = match &base.panorama {
        Some(panorama) => {
            let read = image(&panorama.path).map_err(|message| Error::Image {
                path: panorama.path.clone(),
                message,
            })?;

            if read.height == 0 || read.width != 2 * read.height {
                return Err(Error::PanoramaShape {
                    path: panorama.path.clone(),
                    width: read.width,
                    height: read.height,
                });
            }

            Some(Panorama::new(&read, face_width, panorama.turn))
        }

        None => None,
    };

    let colors = render_base(base, &grid, panorama.as_ref());

    let layers: Vec<(&SkyconfigJsonLayer, Option<Vec<[f64; 4]>>)> = (recipe.layers.iter())
        .map(|&at| {
            let layer = &state.layers[at];
            let terms = match layer {
                SkyconfigJsonLayer::Sheet {
                    cover,
                    softness,
                    billow,
                    detail,
                    size,
                    dark,
                    haze,
                    seed,
                    ..
                } => {
                    let sheet = Sheet {
                        cover: *cover,
                        softness: *softness,
                        billow: *billow,
                        detail: *detail,
                        size: *size,
                        dark: *dark,
                        haze: *haze,
                        seed: *seed,
                    };

                    Some(supersample(&grid, |ray| sheet.shade(ray, light)))
                }

                SkyconfigJsonLayer::Cumulus {
                    count,
                    lowest,
                    highest,
                    size,
                    dark,
                    haze,
                    seed,
                    ..
                } => {
                    let cumulus = Cumulus::place(&CumulusPlacement {
                        count: *count,
                        lowest: *lowest,
                        highest: *highest,
                        size: *size,
                        dark: *dark,
                        haze: *haze,
                        seed: *seed,
                        clear_of: &clear_of,
                    });

                    Some(supersample(&grid, |ray| cumulus.shade(ray, light)))
                }

                SkyconfigJsonLayer::Stars { .. } => None,
            };

            (layer, terms)
        })
        .collect();

    let haze = Lab::from_srgb(Srgb::parse(&base.haze.color));
    let (palette, ids) = pixelate(&grid, &colors, &layers, recipe, haze);

    let pixels = (ids.iter())
        .map(|&id| {
            let [r, g, b] = palette[id];
            [r, g, b, 255]
        })
        .collect();

    Ok(SkygenSky {
        background_kind: kind,
        face_width: recipe.face,
        pixels,
        strength: recipe.strength,
        colors_used: ids.iter().collect::<BTreeSet<_>>().len(),
        palette,
        sprites,
        placements,
    })
}

/// The direction at `azimuth` degrees about the vertical from +Z toward +X
/// and `elevation` degrees above the horizon.
fn direction(azimuth: f64, elevation: f64) -> Vector {
    Vector::from_angles(azimuth.to_radians(), elevation.to_radians())
}

/// The quaternion `[x, y, z, w]` that turns +Z to the direction at
/// `azimuth` and `elevation` degrees with +Y toward the zenith: a turn
/// about +Y by the azimuth after one about +X by the negated elevation.
fn rotation(azimuth: f64, elevation: f64) -> [f64; 4] {
    let (sin_y, cos_y) = libm::sincos(azimuth.to_radians() / 2.0);
    let (sin_x, cos_x) = libm::sincos(-elevation.to_radians() / 2.0);

    [cos_y * sin_x, sin_y * cos_x, -sin_y * sin_x, cos_y * cos_x]
}

#[cfg(test)]
mod tests {
    use crate::{Error, SkygenBackgroundKind, SkygenImage, generate_sky};
    use serde_json::{Value, json};
    use sky_json::SkyconfigJsonFile;

    /// A recipe of one sky 8 pixels wide with every kind of layer and a sun
    /// placed twice, after `change` edits its JSON.
    fn recipe(change: impl FnOnce(&mut Value)) -> SkyconfigJsonFile {
        let mut value = json!({
            "version": 1,
            "main": { "runtimeState": {
                "bases": [{
                    "stops": [{ "at": -90, "color": "#1e2b25" }, { "at": 0, "color": "#9ec6ea" }, { "at": 90, "color": "#2b5fae" }],
                    "haze": { "color": "#b5ccd3", "height": 5, "strength": 0.55 }
                }],
                "layers": [
                    { "kind": "stars", "share": 0.2, "lowest": 3, "colors": ["#ffffff", "#b9c9ff"], "seed": 5 },
                    { "kind": "sheet", "cover": 0.5, "softness": 0.05, "billow": 1.6, "detail": 5, "size": 0.8, "tones": 2, "smoothing": 1, "lit": "#e3ecf7", "shadow": "#b5c9e1", "dark": 0.1, "haze": 9, "seed": 31 },
                    { "kind": "cumulus", "count": 6, "lowest": 2, "highest": 35, "size": 1, "tones": 4, "smoothing": 0, "lit": "#fbf9f3", "shadow": "#a3b3c8", "dark": 0.45, "haze": 9, "seed": 11 }
                ],
                "sprites": [{ "kind": "disc", "side": 3, "colors": ["#fffdf0", "#ffe9c8", "#f4c784"] }],
                "skies": [{
                    "face": 8,
                    "base": 0,
                    "layers": [0, 1, 2],
                    "light": { "azimuth": 50, "elevation": 40, "color": "#fffdf0" },
                    "sprites": [
                        { "sprite": 0, "azimuth": 50, "elevation": 40 },
                        { "sprite": 0, "azimuth": 0, "elevation": 0 }
                    ],
                    "palette": { "kind": "fit", "count": 16 },
                    "dither": 0.6,
                    "strays": true,
                    "strength": 0.5
                }],
                "names": { "skies": { "noon": 0 }, "sprites": { "sun": 0 } }
            } }
        });
        change(&mut value);

        serde_json::from_value(value).unwrap()
    }

    fn no_image(_: &str) -> Result<SkygenImage, String> {
        Err("no images here".to_owned())
    }

    #[test]
    fn a_sky_s_faces_take_its_palette_and_its_sprites_paint_once() {
        let sky = generate_sky(
            &recipe(|_| {}),
            "noon",
            SkygenBackgroundKind::Cube,
            no_image,
        )
        .unwrap();

        assert_eq!((sky.face_width, sky.strength), (8, 0.5));
        assert!(sky.palette.len() >= 16);
        assert!(sky.colors_used > 1 && sky.colors_used <= sky.palette.len());

        assert_eq!(sky.pixels.len(), 6 * 64);
        assert!(
            (sky.pixels.iter()).all(|&[r, g, b, a]| a == 255 && sky.palette.contains(&[r, g, b]))
        );

        let equirect = generate_sky(
            &recipe(|_| {}),
            "noon",
            SkygenBackgroundKind::Equirect,
            no_image,
        )
        .unwrap();
        assert_eq!(equirect.pixels.len(), 32 * 16);

        assert_eq!(sky.sprites.len(), 1);
        assert_eq!(sky.sprites[0].image.width, 3);
        assert!((sky.sprites[0].width - 2.0 * (3.0_f64 / 8.0).atan().to_degrees()).abs() < 1e-12);
        assert_eq!(sky.placements.len(), 2);
        assert_eq!(sky.placements[1].sprite, 0);

        let expected = [
            -0.30997551921944466,
            0.39713126196710286,
            0.144543958452599,
            0.8516507396391465,
        ];
        for (part, expected) in sky.placements[0].rotation.iter().zip(expected) {
            assert!(
                (part - expected).abs() < 1e-12,
                "{:?}",
                sky.placements[0].rotation
            );
        }

        assert_eq!(sky.placements[1].rotation, [0.0, 0.0, 0.0, 1.0]);
        assert_eq!(
            generate_sky(
                &recipe(|_| {}),
                "noon",
                SkygenBackgroundKind::Cube,
                no_image
            )
            .unwrap(),
            sky
        );
    }

    #[test]
    fn a_fixed_palette_holds_only_its_colors() {
        let file = recipe(|value| {
            value["main"]["runtimeState"]["skies"][0]["palette"] =
                json!({ "kind": "fixed", "colors": ["#000000", "#ffffff"] });
        });
        let sky = generate_sky(&file, "noon", SkygenBackgroundKind::Cube, no_image).unwrap();

        assert_eq!(sky.palette, [[0, 0, 0], [255, 255, 255]]);
    }

    #[test]
    fn a_bad_recipe_or_image_errors() {
        let error = generate_sky(
            &recipe(|_| {}),
            "dusk",
            SkygenBackgroundKind::Cube,
            no_image,
        )
        .unwrap_err();
        assert_eq!(
            error.to_string(),
            "the recipe names no sky `dusk`, only `noon`"
        );

        let invalid = recipe(|value| value["main"]["runtimeState"]["skies"][0]["face"] = json!(6));
        assert!(matches!(
            generate_sky(&invalid, "noon", SkygenBackgroundKind::Cube, no_image),
            Err(Error::Invalid(_))
        ));

        let panorama = recipe(|value| {
            value["main"]["runtimeState"]["bases"][0]["panorama"] =
                json!({ "path": "noon.png", "turn": 0, "cap": 90 });
        });
        assert_eq!(
            generate_sky(&panorama, "noon", SkygenBackgroundKind::Cube, no_image),
            Err(Error::Image {
                path: "noon.png".to_owned(),
                message: "no images here".to_owned()
            })
        );

        let square = |_: &str| {
            Ok(SkygenImage {
                width: 4,
                height: 4,
                pixels: vec![[0, 0, 0, 255]; 16],
            })
        };
        assert_eq!(
            generate_sky(&panorama, "noon", SkygenBackgroundKind::Cube, square),
            Err(Error::PanoramaShape {
                path: "noon.png".to_owned(),
                width: 4,
                height: 4
            })
        );

        let wide = |_: &str| {
            Ok(SkygenImage {
                width: 8,
                height: 4,
                pixels: vec![[10, 20, 30, 255]; 32],
            })
        };
        assert!(generate_sky(&panorama, "noon", SkygenBackgroundKind::Cube, wide).is_ok());
    }
}
