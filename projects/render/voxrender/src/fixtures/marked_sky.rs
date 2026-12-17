use crate::{
    BRenderLight, RenderReflections, RenderSky, RenderSkySprite, RenderSkySpritePlacement, SkyFace,
};
use branded_id::U32Id;
use ty_math::TySrgbaU8;

/// The face width of [`marked_sky`].
const FACE_WIDTH: u32 = 16;

/// The side of [`marked_sky`]'s sun.
const SUN_SIDE: u32 = 5;

/// A sky of 16-pixel faces marked so a wrong orientation shows, with a
/// round 5-pixel sun that follows light `sun_id`.
///
/// A face's dark top row and light top left corner tell every turn and flip
/// of it apart. A sun pixel spans the angle a cube pixel spans at a face's
/// center.
pub fn marked_sky(sun_id: U32Id<BRenderLight>) -> RenderSky {
    let faces = SkyFace::ALL.map(|face| {
        let (red, green, blue) = match face {
            SkyFace::PositiveX => (200, 80, 70),
            SkyFace::NegativeX => (70, 180, 190),
            SkyFace::PositiveY => (90, 130, 220),
            SkyFace::NegativeY => (110, 90, 60),
            SkyFace::PositiveZ => (160, 90, 190),
            SkyFace::NegativeZ => (90, 170, 90),
        };

        (0..FACE_WIDTH * FACE_WIDTH)
            .map(|index| {
                let (x, y) = (index % FACE_WIDTH, index / FACE_WIDTH);

                if x < 2 && y < 2 {
                    TySrgbaU8::new(245, 245, 245, 255)
                } else if y == 0 {
                    TySrgbaU8::new(20, 20, 20, 255)
                } else if (x + y) % 2 == 0 {
                    TySrgbaU8::new(red, green, blue, 255)
                } else {
                    TySrgbaU8::new(red + 25, green + 25, blue + 25, 255)
                }
            })
            .collect()
    });

    // A light core ringed by a warmer rim, with clear corners.
    let center = f64::from(SUN_SIDE) / 2.0;
    let pixels = (0..SUN_SIDE * SUN_SIDE)
        .map(|index| {
            let dx = f64::from(index % SUN_SIDE) + 0.5 - center;
            let dy = f64::from(index / SUN_SIDE) + 0.5 - center;
            let distance = (dx * dx + dy * dy).sqrt();

            if distance < 1.5 {
                TySrgbaU8::new(255, 250, 220, 255)
            } else if distance <= center {
                TySrgbaU8::new(255, 200, 120, 255)
            } else {
                TySrgbaU8::new(0, 0, 0, 0)
            }
        })
        .collect();

    let sun = RenderSkySprite {
        side: SUN_SIDE,
        pixels,
        width: 2.0 * (f64::from(SUN_SIDE) / f64::from(FACE_WIDTH)).atan(),
        placement: RenderSkySpritePlacement::Light { light_id: sun_id },
    };

    RenderSky::new(FACE_WIDTH, faces, 1.0, RenderReflections::Sky, vec![sun])
        .expect("the marked sky holds to a sky's checks")
}
