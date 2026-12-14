use crate::{SAMPLES, SkygenImage, Srgb, Vector};
use std::f64::consts::PI;

/// An equirectangular image a base samples by direction, filtered to the
/// faces' sample spacing.
#[derive(Clone, Debug)]
pub struct Panorama {
    /// The two levels of detail the samples blend between, the finer first,
    /// each in linear light.
    levels: [Level; 2],

    /// How far the samples lie from the finer level toward the coarser.
    blend: f64,

    /// The turn about the vertical in radians.
    turn: f64,
}

/// One level of detail.
#[derive(Clone, Debug)]
struct Level {
    width: usize,

    height: usize,

    texels: Vec<[f32; 3]>,
}

impl Panorama {
    /// The panorama `image` turned `turn` degrees, for faces `face_width`
    /// wide. The caller checks the image is twice as wide as it is tall.
    pub fn new(image: &SkygenImage, face_width: usize, turn: f64) -> Self {
        // The texels each sample spans at the middle of a face, as a level
        // of detail.
        let texels_per_sample =
            f64::from(image.width) / (2.0 * PI) * 2.0 / (face_width * SAMPLES) as f64;
        let detail = libm::log2(texels_per_sample).max(0.0);
        let finer = detail.floor() as u32;
        let first = Level::averaged(image, finer);
        let second = first.halved();

        Self {
            levels: [first, second],
            blend: detail - f64::from(finer),
            turn: turn.to_radians(),
        }
    }

    /// The color in linear light along `direction`.
    pub fn color(&self, direction: Vector) -> [f64; 3] {
        let longitude = libm::atan2(direction.x, -direction.z) + self.turn;
        let u = longitude / (2.0 * PI) + 0.5;
        let u = u - u.floor();
        let v = 0.5 - libm::asin(direction.y.clamp(-1.0, 1.0)) / PI;
        let [finer, coarser] = [&self.levels[0], &self.levels[1]].map(|level| level.sample(u, v));

        [0, 1, 2].map(|at| finer[at] + (coarser[at] - finer[at]) * self.blend)
    }
}

impl Level {
    /// The level `shift` halvings down from `image`: each texel averages a
    /// block of `2^shift` pixels each way in linear light.
    fn averaged(image: &SkygenImage, shift: u32) -> Self {
        let (image_width, image_height) = (image.width as usize, image.height as usize);
        let block = 1 << shift;
        let (width, height) = (
            (image_width >> shift).max(1),
            (image_height >> shift).max(1),
        );
        let decode: Vec<f64> = (0..=255).map(Srgb::decode).collect();
        let mut texels = Vec::with_capacity(width * height);

        for y in 0..height {
            for x in 0..width {
                let mut sum = [0.0; 3];
                let mut count = 0.0;

                for py in (y * block)..((y + 1) * block).min(image_height) {
                    for px in (x * block)..((x + 1) * block).min(image_width) {
                        let pixel = image.pixels[py * image_width + px];
                        sum = [0, 1, 2].map(|at| sum[at] + decode[pixel[at] as usize]);
                        count += 1.0;
                    }
                }

                texels.push(sum.map(|part| (part / count) as f32));
            }
        }

        Self {
            width,
            height,
            texels,
        }
    }

    /// The next level down: each texel averages two by two of this one's.
    fn halved(&self) -> Self {
        let (width, height) = ((self.width / 2).max(1), (self.height / 2).max(1));
        let mut texels = Vec::with_capacity(width * height);

        for y in 0..height {
            for x in 0..width {
                let mut sum = [0.0; 3];
                let mut count = 0.0;

                for py in (2 * y)..(2 * y + 2).min(self.height) {
                    for px in (2 * x)..(2 * x + 2).min(self.width) {
                        let texel = self.texels[py * self.width + px];
                        sum = [0, 1, 2].map(|at| sum[at] + texel[at]);
                        count += 1.0;
                    }
                }

                texels.push(sum.map(|part| part / count));
            }
        }

        Self {
            width,
            height,
            texels,
        }
    }

    /// The bilinear sample at `u` and `v`. `u` wraps and `v` clamps.
    fn sample(&self, u: f64, v: f64) -> [f64; 3] {
        let x = u * self.width as f64 - 0.5;
        let y = (v * self.height as f64 - 0.5).clamp(0.0, (self.height - 1) as f64);
        let (x0, y0) = (x.floor(), y.floor());
        let (tx, ty) = (x - x0, y - y0);
        let column = |offset: f64| (x0 + offset).rem_euclid(self.width as f64) as usize;
        let row = |offset: f64| ((y0 + offset) as usize).min(self.height - 1);
        let texel =
            |column: usize, row: usize| self.texels[row * self.width + column].map(f64::from);
        let [left, right] = [column(0.0), column(1.0)];
        let [top, bottom] = [row(0.0), row(1.0)];
        let mix =
            |a: [f64; 3], b: [f64; 3], t: f64| [0, 1, 2].map(|at| a[at] + (b[at] - a[at]) * t);

        mix(
            mix(texel(left, top), texel(right, top), tx),
            mix(texel(left, bottom), texel(right, bottom), tx),
            ty,
        )
    }
}

#[cfg(test)]
mod tests {
    use crate::{Panorama, SkygenImage, Srgb, Vector};

    /// A panorama `width` wide, red on its left half and blue on its right.
    fn halves(width: u32) -> SkygenImage {
        let height = width / 2;
        let pixels = (0..height)
            .flat_map(|_| {
                (0..width).map(move |x| {
                    if x < width / 2 {
                        [255, 0, 0, 255]
                    } else {
                        [0, 0, 255, 255]
                    }
                })
            })
            .collect();

        SkygenImage {
            width,
            height,
            pixels,
        }
    }

    #[test]
    fn a_direction_reads_the_panorama_where_its_longitude_falls() {
        let red = Srgb::decode(255);

        for width in [64, 4096] {
            let panorama = Panorama::new(&halves(width), 8, 0.0);
            let left = panorama.color(Vector::new(-1.0, 0.0, 0.0));
            let right = panorama.color(Vector::new(1.0, 0.0, 0.0));

            assert!(
                (left[0] - red).abs() < 1e-6 && left[2].abs() < 1e-6,
                "{left:?}"
            );
            assert!(
                (right[2] - red).abs() < 1e-6 && right[0].abs() < 1e-6,
                "{right:?}"
            );
        }

        let turned = Panorama::new(&halves(64), 8, 180.0);
        assert!(turned.color(Vector::new(-1.0, 0.0, 0.0))[2] > 0.99);
    }
}
