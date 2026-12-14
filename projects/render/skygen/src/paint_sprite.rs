use crate::{Error, Result, SkygenImage, Srgb};
use sky_json::SkyconfigJsonSprite;
use std::{f64::consts::PI, result::Result as StdResult};

/// A moon's seas, each a center and a radius over its disc.
const SEAS: [[f64; 3]; 5] = [
    [-0.28, -0.3, 0.3],
    [0.12, -0.12, 0.24],
    [0.3, 0.26, 0.2],
    [-0.12, 0.38, 0.16],
    [0.42, -0.36, 0.12],
];

/// The square image `sprite` paints, or reads through `image` when it is
/// hand-drawn.
///
/// A sun is rings of its three colors. A moon is a ball lit from its right:
/// its lit face in the first color, its seas in the second, the band along
/// the terminator and the limb in the third, and the dark side clear. Errors
/// if a hand-drawn image fails to read or is not square.
pub fn paint_sprite(
    sprite: &SkyconfigJsonSprite,
    image: &impl Fn(&str) -> StdResult<SkygenImage, String>,
) -> Result<SkygenImage> {
    let (side, colors, phase) = match sprite {
        SkyconfigJsonSprite::Disc { side, colors } => (*side, colors, None),

        SkyconfigJsonSprite::Moon {
            side,
            colors,
            phase,
        } => (*side, colors, Some(*phase)),

        SkyconfigJsonSprite::Image { path } => {
            let read = image(path).map_err(|message| Error::Image {
                path: path.clone(),
                message,
            })?;

            if read.width != read.height || read.width == 0 {
                return Err(Error::SpriteShape {
                    path: path.clone(),
                    width: read.width,
                    height: read.height,
                });
            }

            return Ok(read);
        }
    };

    let [first, second, third] = [0, 1, 2].map(|at| Srgb::parse(&colors[at]).0);
    let radius = f64::from(side) / 2.0;
    let mut pixels = vec![[0; 4]; (side * side) as usize];

    for y in 0..side {
        for x in 0..side {
            let dx = (f64::from(x) + 0.5 - radius) / radius;
            let dy = (f64::from(y) + 0.5 - radius) / radius;
            let r = libm::hypot(dx, dy);

            if r > 1.0 {
                continue;
            }

            let color = match phase {
                None if r < 0.5 => first,
                None if r < 0.82 => second,
                None => third,

                Some(phase) => {
                    let turn = phase * PI;
                    let lit =
                        dx * libm::sin(turn) + (1.0 - r * r).max(0.0).sqrt() * libm::cos(turn);

                    if lit <= 0.0 {
                        continue;
                    }

                    let sea = (SEAS.iter()).any(|&[sx, sy, sr]| libm::hypot(dx - sx, dy - sy) < sr);

                    if lit < 0.22 || r > 1.0 - 1.2 / radius {
                        third
                    } else if sea {
                        second
                    } else {
                        first
                    }
                }
            };

            pixels[(y * side + x) as usize] = [color[0], color[1], color[2], 255];
        }
    }

    Ok(SkygenImage {
        width: side,
        height: side,
        pixels,
    })
}

#[cfg(test)]
mod tests {
    use crate::{Error, SkygenImage, paint_sprite};
    use sky_json::SkyconfigJsonSprite;

    fn colors() -> [String; 3] {
        ["#ff0000", "#00ff00", "#0000ff"].map(str::to_owned)
    }

    fn no_image(_: &str) -> Result<SkygenImage, String> {
        Err("no images here".to_owned())
    }

    #[test]
    fn a_disc_is_rings_of_its_colors_and_clear_past_its_edge() {
        let disc = SkyconfigJsonSprite::Disc {
            side: 9,
            colors: colors(),
        };
        let image = paint_sprite(&disc, &no_image).unwrap();
        let at = |x: usize, y: usize| image.pixels[y * 9 + x];

        assert_eq!((image.width, image.height), (9, 9));
        assert_eq!(at(4, 4), [255, 0, 0, 255]);
        assert_eq!(at(4, 1), [0, 255, 0, 255]);
        assert_eq!(at(4, 0), [0, 0, 255, 255]);
        assert_eq!(at(0, 0), [0, 0, 0, 0]);
    }

    #[test]
    fn a_half_moon_is_lit_on_its_right() {
        let moon = SkyconfigJsonSprite::Moon {
            side: 16,
            colors: colors(),
            phase: 0.5,
        };
        let image = paint_sprite(&moon, &no_image).unwrap();

        assert_eq!(image.pixels[8 * 16 + 3][3], 0);
        assert_eq!(image.pixels[8 * 16 + 12][3], 255);
    }

    #[test]
    fn a_hand_drawn_sprite_reads_its_square_image() {
        let sprite = SkyconfigJsonSprite::Image {
            path: "moon.png".to_owned(),
        };
        let square = |width, height| {
            move |path: &str| {
                assert_eq!(path, "moon.png");

                Ok(SkygenImage {
                    width,
                    height,
                    pixels: vec![[1, 2, 3, 4]; (width * height) as usize],
                })
            }
        };

        assert_eq!(
            paint_sprite(&sprite, &square(2, 2)).unwrap().pixels,
            [[1, 2, 3, 4]; 4]
        );
        assert_eq!(
            paint_sprite(&sprite, &square(2, 3)),
            Err(Error::SpriteShape {
                path: "moon.png".to_owned(),
                width: 2,
                height: 3
            })
        );
        assert_eq!(
            paint_sprite(&sprite, &no_image),
            Err(Error::Image {
                path: "moon.png".to_owned(),
                message: "no images here".to_owned()
            })
        );
    }
}
