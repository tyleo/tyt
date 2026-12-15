use crate::{IMAGES, INPUT, OUTPUT};
use serde_json::{Value, json};
use sky_json::SkyconfigJsonFile;
use skygen::{SkygenBackgroundKind, SkygenSky, generate_sky};

/// Generates a sky. The input holds a recipe's JSON, `recipe_length` bytes,
/// then the sky's name, `sky_length` bytes. Returns the output's length.
///
/// The output holds:
///
/// 1. the header's length as a little-endian `u32`
/// 2. the header's JSON, which holds `error` when the sky fails to generate
/// 3. the faces' RGBA pixels, then each sprite's
#[unsafe(no_mangle)]
pub extern "C" fn generate(recipe_length: u32, sky_length: u32) -> u32 {
    let (recipe_length, sky_length) = (recipe_length as usize, sky_length as usize);
    let generated = INPUT.with_borrow(|input| {
        if input.len() != recipe_length + sky_length {
            return Err("the input is not as long as the recipe and the name".to_owned());
        }

        let file: SkyconfigJsonFile = serde_json::from_slice(&input[..recipe_length])
            .map_err(|error| format!("the recipe failed to parse: {error}"))?;
        let sky = str::from_utf8(&input[recipe_length..])
            .map_err(|error| format!("the sky's name is not UTF-8: {error}"))?;

        IMAGES.with_borrow(|images| {
            generate_sky(&file, sky, SkygenBackgroundKind::Cube, |path| {
                (images.get(path).cloned()).ok_or_else(|| "the page hasn't loaded it".to_owned())
            })
            .map_err(|error| error.to_string())
        })
    });

    let (header, pixels) = match generated {
        Ok(sky) => (header(&sky), pixels(&sky)),
        Err(error) => (json!({ "error": error }), Vec::new()),
    };
    let header = header.to_string().into_bytes();

    OUTPUT.with_borrow_mut(|output| {
        output.clear();
        output.extend((header.len() as u32).to_le_bytes());
        output.extend(header);
        output.extend(pixels);
        output.len() as u32
    })
}

/// The output's header for `sky`.
fn header(sky: &SkygenSky) -> Value {
    json!({
        "faceWidth": sky.face_width,
        "strength": sky.strength,
        "palette": sky.palette,
        "colorsUsed": sky.colors_used,
        "sprites": (sky.sprites.iter())
            .map(|sprite| json!({ "sprite": sprite.sprite, "side": sprite.image.width, "width": sprite.width }))
            .collect::<Vec<_>>(),
        "placements": (sky.placements.iter())
            .map(|placement| json!({ "sprite": placement.sprite, "rotation": placement.rotation, "sun": placement.sun }))
            .collect::<Vec<_>>(),
    })
}

/// The faces' pixels, then each sprite's.
fn pixels(sky: &SkygenSky) -> Vec<u8> {
    (sky.pixels.iter())
        .chain(sky.sprites.iter().flat_map(|sprite| &sprite.image.pixels))
        .flatten()
        .copied()
        .collect()
}
