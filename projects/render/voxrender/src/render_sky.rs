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

    // The cross the sky came from, rows top to bottom.
    image: Vec<TySrgbaU8>,

    // The cube and its smaller copies, largest first. Each level holds its
    // faces in `SkyFace::ALL` order, with each face's rows top to bottom.
    levels: Vec<Vec<TySrgbU8>>,

    strength: f64,

    sprites: Vec<RenderSkySprite>,
}

impl RenderSky {
    /// The sky in a `width` by `height` image of `pixels`, rows top to
    /// bottom, with `sprites` drawn in order over the cube.
    ///
    /// # Arguments
    ///
    /// 1. `width`, `height`, `pixels`: the cross, four faces across and
    ///    three down
    /// 2. `strength`: how much light the sky's pixels carry into
    ///    reflections, finite and zero or more
    /// 3. `sprites`: each a square of the image within one spare square of
    ///    the cross
    ///
    /// # Errors
    ///
    /// Errors if the image is not a cross of square faces a power of two
    /// wide, a cube pixel is not opaque, the strength is out of range, or a
    /// sprite's square, width, or rotation is. The lights sprites follow go
    /// unchecked here.
    pub fn new(
        width: u32,
        height: u32,
        pixels: Vec<TySrgbaU8>,
        strength: f64,
        sprites: Vec<RenderSkySprite>,
    ) -> Result<Self> {
        if pixels.len() != width as usize * height as usize {
            return Err(Error::SkyImageLength {
                width,
                height,
                length: pixels.len(),
            });
        }

        let face_width = width / 4;

        if !width.is_multiple_of(4)
            || !height.is_multiple_of(3)
            || height / 3 != face_width
            || !face_width.is_power_of_two()
        {
            return Err(Error::SkyImageShape { width, height });
        }

        if !(strength.is_finite() && strength >= 0.0) {
            return Err(Error::SkyStrength { strength });
        }

        for (index, sprite) in sprites.iter().enumerate() {
            check_sprite(index, sprite, face_width)?;
        }

        let side = face_width as usize;
        let mut cube = Vec::with_capacity(6 * side * side);

        for face in SkyFace::ALL {
            let (column, row) = face.cross_square();

            for y in row * face_width..(row + 1) * face_width {
                for x in column * face_width..(column + 1) * face_width {
                    let pixel = pixels[y as usize * width as usize + x as usize];

                    if pixel.alpha != u8::MAX {
                        return Err(Error::SkyNotOpaque { x, y });
                    }

                    cube.push(TySrgbU8::new(pixel.red, pixel.green, pixel.blue));
                }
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
            image: pixels,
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

    /// The pixel at column `x` and row `y` of sprite `sprite`'s square, or
    /// `None` if the sky has no such sprite or the pixel lies outside its
    /// square.
    pub fn sprite_pixel(&self, sprite: usize, x: u32, y: u32) -> Option<TySrgbaU8> {
        let sprite = self.sprites.get(sprite)?;

        if x >= sprite.side || y >= sprite.side {
            return None;
        }

        let column = (sprite.x + x) as usize;
        let row = (sprite.y + y) as usize;

        Some(self.image[row * (4 * self.face_width as usize) + column])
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

/// Errors unless sprite `index`'s square lies within one spare square of a
/// cross of faces `face_width` wide, and its width and any rotation of its
/// own are in range.
fn check_sprite(index: usize, sprite: &RenderSkySprite, face_width: u32) -> Result<()> {
    let square = |start: u32| start / face_width;

    // The square's last column and row. They overflow only far past any
    // cross.
    let last = sprite
        .side
        .checked_sub(1)
        .and_then(|reach| Some((sprite.x.checked_add(reach)?, sprite.y.checked_add(reach)?)));

    let fits = last.is_some_and(|(last_x, last_y)| {
        let column = square(sprite.x);
        let row = square(sprite.y);

        square(last_x) == column
            && square(last_y) == row
            && column < 4
            && row < 3
            && SkyFace::ALL
                .into_iter()
                .all(|face| face.cross_square() != (column, row))
    });

    if !fits {
        return Err(Error::SpriteSquare {
            sprite: index,
            x: sprite.x,
            y: sprite.y,
            side: sprite.side,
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

    fn cross(face_width: u32) -> (u32, u32, Vec<TySrgbaU8>) {
        let width = 4 * face_width;
        let height = 3 * face_width;

        (width, height, vec![OPAQUE; (width * height) as usize])
    }

    fn sprite(x: u32, y: u32, side: u32) -> RenderSkySprite {
        RenderSkySprite {
            x,
            y,
            side,
            width: 0.1,
            placement: RenderSkySpritePlacement::Rotation {
                rotation: TyQuaternionF64::IDENTITY,
            },
        }
    }

    fn sky_with(sprites: Vec<RenderSkySprite>) -> Result<RenderSky, Error> {
        let (width, height, pixels) = cross(8);

        RenderSky::new(width, height, pixels, 1.0, sprites)
    }

    #[test]
    fn the_cross_maps_each_face_from_its_square() {
        let sky = marked_sky(U32Id::from_u32(0));
        let width = sky.face_width();

        for face in SkyFace::ALL {
            let (column, row) = face.cross_square();

            for y in 0..width {
                for x in 0..width {
                    let texel = SkyTexel { face, x, y };
                    let image =
                        sky.image[((row * width + y) * 4 * width + column * width + x) as usize];

                    assert_eq!(
                        sky.cube_pixel(0, texel),
                        Some(TySrgbU8::new(image.red, image.green, image.blue))
                    );
                }
            }
        }

        assert_eq!(
            sky.cube_pixel(
                0,
                SkyTexel {
                    face: SkyFace::PositiveX,
                    x: width,
                    y: 0
                }
            ),
            None
        );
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
        let (width, height, mut pixels) = cross(2);

        for (index, pixel) in pixels.iter_mut().enumerate() {
            let (x, y) = (index as u32 % width, index as u32 / width);
            let value = if (x + y) % 2 == 0 { 0 } else { 255 };
            *pixel = TySrgbaU8::new(value, value, value, 255);
        }

        let sky = RenderSky::new(width, height, pixels, 1.0, Vec::new()).unwrap();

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
        let (width, height, mut pixels) = cross(8);
        pixels[(3 * 8) as usize] = TySrgbaU8::new(255, 0, 0, 255);
        pixels[(3 * 8 + 1) as usize] = TySrgbaU8::new(0, 255, 0, 0);
        pixels[(width + 3 * 8) as usize] = TySrgbaU8::new(255, 0, 0, 255);
        pixels[(width + 3 * 8 + 1) as usize] = TySrgbaU8::new(0, 255, 0, 0);

        let sky = RenderSky::new(width, height, pixels, 1.0, vec![sprite(24, 0, 2)]).unwrap();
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
        let (width, height, mut pixels) = cross(8);
        pixels.fill(TySrgbaU8::new(0, 0, 0, 255));
        pixels[(3 * 8) as usize] = TySrgbaU8::new(255, 255, 255, 128);

        let sky = RenderSky::new(width, height, pixels, 1.0, vec![sprite(24, 0, 1)]).unwrap();
        let color = sky.backdrop_color(TyVector3F64::Z, &[TyQuaternionF64::IDENTITY]);

        // Linear 128/255 of white over black encodes near 188.
        let expected = TySrgbF32::from_linear(TyLinSrgbF32::new(1.0, 1.0, 1.0) * (128.0 / 255.0))
            .into_format::<u8>();
        assert_eq!(color, expected);
    }

    #[test]
    fn a_bad_sky_errors() {
        let (width, height, pixels) = cross(8);
        assert_eq!(
            RenderSky::new(width, height, pixels[1..].to_vec(), 1.0, Vec::new()),
            Err(Error::SkyImageLength {
                width,
                height,
                length: pixels.len() - 1,
            })
        );

        let shape = |width: u32, height: u32| {
            RenderSky::new(
                width,
                height,
                vec![OPAQUE; (width * height) as usize],
                1.0,
                Vec::new(),
            )
        };
        assert_eq!(
            shape(24, 18),
            Err(Error::SkyImageShape {
                width: 24,
                height: 18
            })
        );
        assert_eq!(
            shape(32, 32),
            Err(Error::SkyImageShape {
                width: 32,
                height: 32
            })
        );
        assert_eq!(
            shape(0, 0),
            Err(Error::SkyImageShape {
                width: 0,
                height: 0
            })
        );
        assert!(shape(4, 3).is_ok());

        let (width, height, mut pixels) = cross(8);
        let (column, row) = SkyFace::NegativeY.cross_square();
        let (x, y) = (column * 8 + 3, row * 8 + 5);
        pixels[(y * width + x) as usize].alpha = 254;
        assert_eq!(
            RenderSky::new(width, height, pixels, 1.0, Vec::new()),
            Err(Error::SkyNotOpaque { x, y })
        );

        let (width, height, mut pixels) = cross(8);
        pixels[0].alpha = 0;
        assert!(RenderSky::new(width, height, pixels, 1.0, Vec::new()).is_ok());

        for strength in [-1.0, f64::NAN, f64::INFINITY] {
            let (width, height, pixels) = cross(8);
            let error = RenderSky::new(width, height, pixels, strength, Vec::new()).unwrap_err();
            assert!(matches!(error, Error::SkyStrength { .. }));
        }
    }

    #[test]
    fn a_sprite_fits_one_spare_square() {
        // Every spare square takes a sprite that fills it.
        for (column, row) in [(0, 0), (2, 0), (3, 0), (0, 2), (2, 2), (3, 2)] {
            assert!(sky_with(vec![sprite(column * 8, row * 8, 8)]).is_ok());
        }

        let square =
            |x: u32, y: u32, side: u32| sky_with(vec![sprite(0, 0, 1), sprite(x, y, side)]);
        let refused = |x: u32, y: u32, side: u32| {
            Err(Error::SpriteSquare {
                sprite: 1,
                x,
                y,
                side,
            })
        };

        // On a face, across two squares, past the cross, or empty.
        assert_eq!(square(8, 8, 2), refused(8, 8, 2));
        assert_eq!(square(20, 0, 5), refused(20, 0, 5));
        assert_eq!(square(30, 0, 3), refused(30, 0, 3));
        assert_eq!(square(24, 23, 2), refused(24, 23, 2));
        assert_eq!(square(24, 0, 0), refused(24, 0, 0));
        assert_eq!(square(u32::MAX, 0, 2), refused(u32::MAX, 0, 2));
    }

    #[test]
    fn a_sprite_width_and_rotation_hold_to_their_ranges() {
        for width in [0.0, PI, f64::NAN] {
            let mut bad = sprite(24, 0, 2);
            bad.width = width;

            let error = sky_with(vec![bad]).unwrap_err();
            assert!(matches!(error, Error::SpriteWidth { sprite: 0, .. }));
        }

        let mut bad = sprite(24, 0, 2);
        bad.placement = RenderSkySpritePlacement::Rotation {
            rotation: TyQuaternionF64::from_xyzw(0.0, 0.0, 0.0, 2.0),
        };
        assert_eq!(
            sky_with(vec![bad]),
            Err(Error::NonUnitSpriteRotation { sprite: 0 })
        );

        // A light a sprite follows is the scene's to check.
        let mut following = sprite(24, 0, 2);
        following.placement = RenderSkySpritePlacement::Light {
            light_id: U32Id::<BRenderLight>::from_u32(7),
        };
        assert!(sky_with(vec![following]).is_ok());
    }
}
