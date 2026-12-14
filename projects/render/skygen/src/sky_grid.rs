use crate::{SkygenBackgroundKind, Vector, face_direction};
use std::f64::consts::{PI, TAU};

/// The images a generated sky's pixels lie in, each `width` by `height`.
/// A pixel's index runs image, row, column.
#[derive(Clone, Copy, Debug)]
pub struct SkyGrid {
    /// The kind of background whose images these are.
    pub kind: SkygenBackgroundKind,

    /// The number of images: a cube's six faces, or one.
    pub images: usize,

    /// Each image's width in pixels.
    pub width: usize,

    /// Each image's height in pixels.
    pub height: usize,
}

impl SkyGrid {
    /// The grid of a background of `kind` for faces `face_width` wide.
    pub fn new(kind: SkygenBackgroundKind, face_width: usize) -> Self {
        match kind {
            SkygenBackgroundKind::Cube => SkyGrid {
                kind,
                images: 6,
                width: face_width,
                height: face_width,
            },

            SkygenBackgroundKind::Equirect => SkyGrid {
                kind,
                images: 1,
                width: 4 * face_width,
                height: 2 * face_width,
            },
        }
    }

    /// The number of pixels.
    pub fn pixels(&self) -> usize {
        self.images * self.width * self.height
    }

    /// The direction through the point `x` and `y` of `image`, each running
    /// from `0` at the left or top edge to `1` at the right or bottom.
    pub fn direction(&self, image: usize, x: f64, y: f64) -> Vector {
        match self.kind {
            SkygenBackgroundKind::Cube => face_direction(image, x, y),

            SkygenBackgroundKind::Equirect => {
                let (sin_azimuth, cos_azimuth) = libm::sincos((x - 0.5) * TAU);
                let (sin_elevation, cos_elevation) = libm::sincos((0.5 - y) * PI);

                Vector::new(
                    sin_azimuth * cos_elevation,
                    sin_elevation,
                    -cos_azimuth * cos_elevation,
                )
            }
        }
    }
}
