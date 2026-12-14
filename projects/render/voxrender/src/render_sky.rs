use crate::{Error, RenderSkySprite, RenderSkySpritePlacement, Result, SkyFace, SkyTexel};
use std::f64::consts::PI;
use ty_math::{
    TyLinSrgbF32, TyQuaternionExt, TyQuaternionF64, TySrgbF32, TySrgbU8, TySrgbaU8, TyVector3F64,
    UNIT_ROTATION_TOLERANCE,
};

/// A pixel-art sky at infinity: a cube's six faces and the sprites drawn
/// over them, read by direction alone. Levels after the cube hold its
/// smaller copies, each pixel the average of four in linear light.
#[derive(Clone, Debug, PartialEq)]
pub struct RenderSky {
    face_width: u32,

    // The cube and its smaller copies, largest first. Each level holds its
    // faces in `SkyFace::ALL` order, with each face's rows top to bottom.
    levels: Vec<Vec<TySrgbU8>>,

    strength: f64,

    sprites: Vec<RenderSkySprite>,
}

impl RenderSky {
    /// The sky whose cube has `faces`, with `sprites` drawn in order over
    /// it.
    ///
    /// # Arguments
    ///
    /// 1. `face_width`: each face's side in pixels, a power of two
    /// 2. `faces`: each face's pixels in [`SkyFace::ALL`] order, rows top to
    ///    bottom as [`SkyFace`] runs them
    /// 3. `strength`: how much light the sky's pixels carry into
    ///    reflections, finite and zero or more
    ///
    /// # Errors
    ///
    /// Errors if:
    ///
    /// 1. the face width is not a power of two
    /// 2. a face holds other than its square of pixels, or a pixel that is
    ///    not opaque
    /// 3. the strength is out of range
    /// 4. a sprite's image, width, or rotation is invalid
    ///
    /// The lights sprites follow go unchecked here.
    pub fn new(
        face_width: u32,
        faces: [Vec<TySrgbaU8>; 6],
        strength: f64,
        sprites: Vec<RenderSkySprite>,
    ) -> Result<Self> {
        if !face_width.is_power_of_two() {
            return Err(Error::SkyFaceWidth { face_width });
        }

        if !(strength.is_finite() && strength >= 0.0) {
            return Err(Error::SkyStrength { strength });
        }

        for (index, sprite) in sprites.iter().enumerate() {
            check_sprite(index, sprite)?;
        }

        let side = face_width as usize;
        let mut cube = Vec::with_capacity(6 * side * side);

        for (face, pixels) in SkyFace::ALL.into_iter().zip(faces) {
            if pixels.len() != side * side {
                return Err(Error::SkyFaceLength {
                    face,
                    face_width,
                    length: pixels.len(),
                });
            }

            for (index, pixel) in pixels.into_iter().enumerate() {
                if pixel.alpha != u8::MAX {
                    return Err(Error::SkyNotOpaque {
                        face,
                        x: (index % side) as u32,
                        y: (index / side) as u32,
                    });
                }

                cube.push(TySrgbU8::new(pixel.red, pixel.green, pixel.blue));
            }
        }

        let mut levels = vec![cube];
        let mut level_width = face_width;

        while level_width > 1 {
            let halved = halve(levels.last().expect("the cube is a level"), level_width);
            levels.push(halved);
            level_width /= 2;
        }

        Ok(RenderSky {
            face_width,
            levels,
            strength,
            sprites,
        })
    }

    /// The cube's face width in pixels, a power of two.
    pub fn face_width(&self) -> u32 {
        self.face_width
    }

    /// How much light the sky's pixels carry into reflections.
    pub fn strength(&self) -> f64 {
        self.strength
    }

    /// The sprites, in the order they draw.
    pub fn sprites(&self) -> &[RenderSkySprite] {
        &self.sprites
    }

    /// The number of levels: the cube and its smaller copies, from the face
    /// width down to one pixel.
    pub fn level_count(&self) -> usize {
        self.levels.len()
    }

    /// The face width of `level` in pixels, or `None` if the sky has no
    /// such level. Level 0 is the cube itself.
    pub fn level_width(&self, level: usize) -> Option<u32> {
        (level < self.levels.len()).then(|| self.face_width >> level)
    }

    /// The level whose pixels come nearest `width` across on a log scale,
    /// where a face spans 2: `floor(log2(width * face_width / 2) + 0.5)`.
    /// Level 0 takes any narrower width and the last level any wider one.
    /// Panics unless `width` is finite and zero or more.
    pub fn level_for_width(&self, width: f64) -> usize {
        assert!(
            width.is_finite() && width >= 0.0,
            "a width is finite and zero or more"
        );

        let nearest = ((width * f64::from(self.face_width) / 2.0).log2() + 0.5).floor();

        if nearest <= 0.0 {
            0
        } else {
            (nearest as usize).min(self.levels.len() - 1)
        }
    }

    /// The pixels of `level`, its faces in [`SkyFace::ALL`] order with each
    /// face's rows top to bottom. `None` if the sky has no such level.
    pub fn level_pixels(&self, level: usize) -> Option<&[TySrgbU8]> {
        self.levels.get(level).map(Vec::as_slice)
    }

    /// The pixel at `texel` on `level`, or `None` if the sky has no such
    /// level or the texel lies outside its faces.
    pub fn cube_pixel(&self, level: usize, texel: SkyTexel) -> Option<TySrgbU8> {
        let width = self.level_width(level)?;

        if texel.x >= width || texel.y >= width {
            return None;
        }

        let side = width as usize;
        let index = (texel.face.index() * side + texel.y as usize) * side + texel.x as usize;

        Some(self.levels[level][index])
    }

    /// The pixel of `level` that `direction` looks through, by
    /// [`SkyTexel::from_direction`], or `None` if the sky has no such level.
    pub fn cube_color(&self, direction: TyVector3F64, level: usize) -> Option<TySrgbU8> {
        let width = self.level_width(level)?;

        self.cube_pixel(level, SkyTexel::from_direction(direction, width))
    }

    /// The pixel at column `x` and row `y` of sprite `sprite`'s image, or
    /// `None` if the sky has no such sprite or the pixel lies outside its
    /// image.
    pub fn sprite_pixel(&self, sprite: usize, x: u32, y: u32) -> Option<TySrgbaU8> {
        let sprite = self.sprites.get(sprite)?;

        if x >= sprite.side || y >= sprite.side {
            return None;
        }

        Some(sprite.pixels[y as usize * sprite.side as usize + x as usize])
    }

    /// The sky's color along `direction` as drawn: the cube's pixel, with
    /// each sprite drawn over it in order where the direction lies at or
    /// above the horizon. A sprite's pixel lies over the cube by its alpha
    /// in linear light. `rotations` holds each sprite's rotation, in order,
    /// as [`RenderScene::sky_sprite_rotations`](crate::RenderScene::sky_sprite_rotations)
    /// resolves them.
    ///
    /// Panics if `rotations` and the sprites differ in number, or
    /// `direction` is zero or not finite.
    pub fn backdrop_color(
        &self,
        direction: TyVector3F64,
        rotations: &[TyQuaternionF64],
    ) -> TySrgbU8 {
        assert_eq!(
            rotations.len(),
            self.sprites.len(),
            "each sprite has one rotation"
        );

        let mut color = self
            .cube_color(direction, 0)
            .expect("the cube is the sky's first level");

        if direction.y < 0.0 {
            return color;
        }

        for (index, (sprite, &rotation)) in self.sprites.iter().zip(rotations).enumerate() {
            let Some((x, y)) = sprite.pixel_at(direction, rotation) else {
                continue;
            };

            let pixel = self
                .sprite_pixel(index, x, y)
                .expect("a sprite's pixel lies in its square");

            color = over(pixel, color);
        }

        color
    }
}

/// Errors unless sprite `index`'s image holds its square of pixels, and its
/// width and any rotation of its own are in range.
fn check_sprite(index: usize, sprite: &RenderSkySprite) -> Result<()> {
    if sprite.side == 0 {
        return Err(Error::SpriteSide { sprite: index });
    }

    let side = sprite.side as usize;

    if sprite.pixels.len() != side * side {
        return Err(Error::SpriteImageLength {
            sprite: index,
            side: sprite.side,
            length: sprite.pixels.len(),
        });
    }

    if !(sprite.width > 0.0 && sprite.width < PI) {
        return Err(Error::SpriteWidth {
            sprite: index,
            width: sprite.width,
        });
    }

    if let RenderSkySpritePlacement::Rotation { rotation } = sprite.placement
        && !rotation.is_normalized_within(UNIT_ROTATION_TOLERANCE)
    {
        return Err(Error::NonUnitSpriteRotation { sprite: index });
    }

    Ok(())
}

/// The next smaller copy of `level`, whose faces are `width` pixels wide:
/// each pixel the average of the four it covers, in linear light.
fn halve(level: &[TySrgbU8], width: u32) -> Vec<TySrgbU8> {
    let side = width as usize;
    let half = side / 2;
    let linear = |x: usize, y: usize, face: usize| -> TyLinSrgbF32 {
        level[(face * side + y) * side + x]
            .into_format::<f32>()
            .into_linear()
    };

    let mut halved = Vec::with_capacity(6 * half * half);

    for face in 0..6 {
        for y in 0..half {
            for x in 0..half {
                let sum = linear(2 * x, 2 * y, face)
                    + linear(2 * x + 1, 2 * y, face)
                    + linear(2 * x, 2 * y + 1, face)
                    + linear(2 * x + 1, 2 * y + 1, face);

                halved.push(TySrgbF32::from_linear(sum / 4.0).into_format::<u8>());
            }
        }
    }

    halved
}

/// `sprite` over `cube` by the sprite's alpha, in linear light.
fn over(sprite: TySrgbaU8, cube: TySrgbU8) -> TySrgbU8 {
    match sprite.alpha {
        0 => cube,

        u8::MAX => TySrgbU8::new(sprite.red, sprite.green, sprite.blue),

        alpha => {
            let alpha = f32::from(alpha) / f32::from(u8::MAX);
            let top = TySrgbU8::new(sprite.red, sprite.green, sprite.blue)
                .into_format::<f32>()
                .into_linear();
            let bottom = cube.into_format::<f32>().into_linear();

            TySrgbF32::from_linear(top * alpha + bottom * (1.0 - alpha)).into_format::<u8>()
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::{
        BRenderLight, Error, RenderSky, RenderSkySprite, RenderSkySpritePlacement, SkyFace,
        SkyTexel, fixtures::marked_sky,
    };
    use branded_id::U32Id;
    use std::f64::consts::PI;
    use ty_math::{TyLinSrgbF32, TyQuaternionF64, TySrgbF32, TySrgbU8, TySrgbaU8, TyVector3F64};

    const OPAQUE: TySrgbaU8 = TySrgbaU8::new(10, 20, 30, 255);

    const CLEAR: TySrgbaU8 = TySrgbaU8::new(0, 0, 0, 0);

    fn faces(face_width: u32) -> [Vec<TySrgbaU8>; 6] {
        SkyFace::ALL.map(|_| vec![OPAQUE; (face_width * face_width) as usize])
    }

    fn sprite(pixels: Vec<TySrgbaU8>) -> RenderSkySprite {
        RenderSkySprite {
            side: (pixels.len() as f64).sqrt() as u32,
            pixels,
            width: 0.1,
            placement: RenderSkySpritePlacement::Rotation {
                rotation: TyQuaternionF64::IDENTITY,
            },
        }
    }

    fn sky_with(sprites: Vec<RenderSkySprite>) -> Result<RenderSky, Error> {
        RenderSky::new(8, faces(8), 1.0, sprites)
    }

    #[test]
    fn each_face_reads_from_its_own_pixels() {
        // Each pixel encodes its face and its place on the face.
        let pixel = |face: usize, index: usize| TySrgbaU8::new(face as u8, index as u8, 0, 255);
        let faces =
            SkyFace::ALL.map(|face| (0..16).map(|index| pixel(face.index(), index)).collect());
        let sky = RenderSky::new(4, faces, 1.0, Vec::new()).unwrap();

        for face in SkyFace::ALL {
            for y in 0..4 {
                for x in 0..4 {
                    let expected = pixel(face.index(), (y * 4 + x) as usize);

                    assert_eq!(
                        sky.cube_pixel(0, SkyTexel { face, x, y }),
                        Some(TySrgbU8::new(expected.red, expected.green, expected.blue))
                    );
                }
            }
        }

        let past = SkyTexel {
            face: SkyFace::PositiveX,
            x: 4,
            y: 0,
        };
        assert_eq!(sky.cube_pixel(0, past), None);
    }

    #[test]
    fn a_smaller_copy_holds_the_average_of_four_in_linear_light() {
        let sky = marked_sky(U32Id::from_u32(0));

        assert_eq!(sky.level_count(), 5);
        assert_eq!(sky.level_width(4), Some(1));
        assert_eq!(sky.level_width(5), None);

        for level in 1..sky.level_count() {
            let width = sky.level_width(level).unwrap();

            for face in SkyFace::ALL {
                for y in 0..width {
                    for x in 0..width {
                        let above = |dx: u32, dy: u32| {
                            sky.cube_pixel(
                                level - 1,
                                SkyTexel {
                                    face,
                                    x: 2 * x + dx,
                                    y: 2 * y + dy,
                                },
                            )
                            .unwrap()
                            .into_format::<f32>()
                            .into_linear()
                        };

                        let average = (above(0, 0) + above(1, 0) + above(0, 1) + above(1, 1)) / 4.0;

                        assert_eq!(
                            sky.cube_pixel(level, SkyTexel { face, x, y }),
                            Some(TySrgbF32::from_linear(average).into_format::<u8>())
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn a_smaller_copy_of_two_colors_lands_between_them_in_linear_light() {
        // Black and white in a checker average to linear one half. sRGB
        // encodes that as 188, where a naive average gives 128.
        let checker = (0..4)
            .map(|index| {
                let value = if (index % 2 + index / 2) % 2 == 0 {
                    0
                } else {
                    255
                };
                TySrgbaU8::new(value, value, value, 255)
            })
            .collect::<Vec<_>>();
        let sky =
            RenderSky::new(2, SkyFace::ALL.map(|_| checker.clone()), 1.0, Vec::new()).unwrap();

        for face in SkyFace::ALL {
            let texel = SkyTexel { face, x: 0, y: 0 };
            assert_eq!(sky.cube_pixel(1, texel), Some(TySrgbU8::new(188, 188, 188)));
        }
    }

    #[test]
    fn a_width_reads_the_level_whose_pixels_come_nearest_it() {
        // The marked sky's faces are 16 wide, so a cube pixel spans 1/8.
        let sky = marked_sky(U32Id::from_u32(0));

        assert_eq!(sky.level_for_width(0.0), 0);
        assert_eq!(sky.level_for_width(0.001), 0);
        assert_eq!(sky.level_for_width(0.125), 0);
        assert_eq!(sky.level_for_width(0.25), 1);
        assert_eq!(sky.level_for_width(0.34), 1);
        assert_eq!(sky.level_for_width(0.36), 2);
        assert_eq!(sky.level_for_width(1.0), 3);
        assert_eq!(sky.level_for_width(2.0), 4);
        assert_eq!(sky.level_for_width(100.0), 4);
    }

    #[test]
    fn the_backdrop_draws_sprites_over_the_cube_down_to_the_horizon() {
        // A 2-pixel sprite: opaque red on the left, clear on the right.
        let red = TySrgbaU8::new(255, 0, 0, 255);
        let clear_green = TySrgbaU8::new(0, 255, 0, 0);
        let sky = sky_with(vec![sprite(vec![red, clear_green, red, clear_green])]).unwrap();
        let cube = TySrgbU8::new(10, 20, 30);
        let rotations = [TyQuaternionF64::IDENTITY];

        // The sprite at rest sits at +Z, and its left lies toward +X.
        let left = TyVector3F64::new(0.02, 0.0, 1.0);
        let right = TyVector3F64::new(-0.02, 0.0, 1.0);
        assert_eq!(
            sky.backdrop_color(left, &rotations),
            TySrgbU8::new(255, 0, 0)
        );
        assert_eq!(sky.backdrop_color(right, &rotations), cube);

        // Below the horizon the sprite stops.
        let below = TyVector3F64::new(0.02, -0.01, 1.0);
        assert_eq!(sky.backdrop_color(below, &rotations), cube);

        // Away from the sprite the cube shows.
        assert_eq!(sky.backdrop_color(TyVector3F64::X, &rotations), cube);
    }

    #[test]
    fn a_sprite_pixel_lies_over_the_cube_by_its_alpha_in_linear_light() {
        let black = SkyFace::ALL.map(|_| vec![TySrgbaU8::new(0, 0, 0, 255); 64]);
        let half_white = sprite(vec![TySrgbaU8::new(255, 255, 255, 128)]);
        let sky = RenderSky::new(8, black, 1.0, vec![half_white]).unwrap();
        let color = sky.backdrop_color(TyVector3F64::Z, &[TyQuaternionF64::IDENTITY]);

        // Linear 128/255 of white over black encodes near 188.
        let expected = TySrgbF32::from_linear(TyLinSrgbF32::new(1.0, 1.0, 1.0) * (128.0 / 255.0))
            .into_format::<u8>();
        assert_eq!(color, expected);
    }

    #[test]
    fn a_bad_sky_errors() {
        for face_width in [0, 3, 12] {
            assert_eq!(
                RenderSky::new(face_width, faces(face_width), 1.0, Vec::new()),
                Err(Error::SkyFaceWidth { face_width })
            );
        }
        assert!(RenderSky::new(1, faces(1), 1.0, Vec::new()).is_ok());

        let mut short = faces(8);
        short[SkyFace::PositiveZ.index()].pop();
        assert_eq!(
            RenderSky::new(8, short, 1.0, Vec::new()),
            Err(Error::SkyFaceLength {
                face: SkyFace::PositiveZ,
                face_width: 8,
                length: 63,
            })
        );

        let mut clear = faces(8);
        clear[SkyFace::NegativeY.index()][5 * 8 + 3].alpha = 254;
        assert_eq!(
            RenderSky::new(8, clear, 1.0, Vec::new()),
            Err(Error::SkyNotOpaque {
                face: SkyFace::NegativeY,
                x: 3,
                y: 5,
            })
        );

        for strength in [-1.0, f64::NAN, f64::INFINITY] {
            let error = RenderSky::new(8, faces(8), strength, Vec::new()).unwrap_err();
            assert!(matches!(error, Error::SkyStrength { .. }));
        }
    }

    #[test]
    fn a_sprite_holds_its_square_of_pixels() {
        assert!(sky_with(vec![sprite(vec![CLEAR; 9])]).is_ok());

        let mut empty = sprite(Vec::new());
        assert_eq!(
            sky_with(vec![sprite(vec![CLEAR]), empty.clone()]),
            Err(Error::SpriteSide { sprite: 1 })
        );

        empty.side = 3;
        empty.pixels = vec![CLEAR; 8];
        assert_eq!(
            sky_with(vec![empty]),
            Err(Error::SpriteImageLength {
                sprite: 0,
                side: 3,
                length: 8,
            })
        );
    }

    #[test]
    fn a_sprite_width_and_rotation_hold_to_their_ranges() {
        for width in [0.0, PI, f64::NAN] {
            let mut bad = sprite(vec![CLEAR; 4]);
            bad.width = width;

            let error = sky_with(vec![bad]).unwrap_err();
            assert!(matches!(error, Error::SpriteWidth { sprite: 0, .. }));
        }

        let mut bad = sprite(vec![CLEAR; 4]);
        bad.placement = RenderSkySpritePlacement::Rotation {
            rotation: TyQuaternionF64::from_xyzw(0.0, 0.0, 0.0, 2.0),
        };
        assert_eq!(
            sky_with(vec![bad]),
            Err(Error::NonUnitSpriteRotation { sprite: 0 })
        );

        // A light a sprite follows is the scene's to check.
        let mut following = sprite(vec![CLEAR; 4]);
        following.placement = RenderSkySpritePlacement::Light {
            light_id: U32Id::<BRenderLight>::from_u32(7),
        };
        assert!(sky_with(vec![following]).is_ok());
    }
}
