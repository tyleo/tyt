use crate::Srgb;

/// A color in OKLab.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Lab(pub [f64; 3]);

impl Lab {
    /// The linear sRGB `color` in OKLab.
    pub fn from_linear([r, g, b]: [f64; 3]) -> Self {
        let l = libm::cbrt(0.4122214708 * r + 0.5363325363 * g + 0.0514459929 * b);
        let m = libm::cbrt(0.2119034982 * r + 0.6806995451 * g + 0.1073969566 * b);
        let s = libm::cbrt(0.0883024619 * r + 0.2817188376 * g + 0.6299787005 * b);

        Self([
            0.2104542553 * l + 0.7936177850 * m - 0.0040720468 * s,
            1.9779984951 * l - 2.4285922050 * m + 0.4505937099 * s,
            0.0259040371 * l + 0.7827717662 * m - 0.8086757660 * s,
        ])
    }

    /// The 8-bit sRGB `color` in OKLab.
    pub fn from_srgb(color: Srgb) -> Self {
        Self::from_linear(color.to_linear())
    }

    /// The color in linear sRGB, unclamped.
    pub fn to_linear(self) -> [f64; 3] {
        let [lightness, a, b] = self.0;
        let cube = |value: f64| value * value * value;
        let l = cube(lightness + 0.3963377774 * a + 0.2158037573 * b);
        let m = cube(lightness - 0.1055613458 * a - 0.0638541728 * b);
        let s = cube(lightness - 0.0894841775 * a - 1.2914855480 * b);

        [
            4.0767416621 * l - 3.3077115913 * m + 0.2309699292 * s,
            -1.2684380046 * l + 2.6097574011 * m - 0.3413193965 * s,
            -0.0041960863 * l - 0.7034186147 * m + 1.7076147010 * s,
        ]
    }

    /// The nearest 8-bit sRGB color.
    pub fn to_srgb(self) -> Srgb {
        Srgb::from_linear(self.to_linear())
    }

    /// The color `t` of the way from `self` to `other`.
    pub fn mix(self, other: Self, t: f64) -> Self {
        let [a, b] = [self.0, other.0];

        Self([0, 1, 2].map(|at| a[at] + (b[at] - a[at]) * t))
    }

    /// The squared distance to `other`.
    pub fn distance_squared(self, other: Self) -> f64 {
        let [a, b] = [self.0, other.0];

        (0..3).map(|at| (a[at] - b[at]) * (a[at] - b[at])).sum()
    }
}
