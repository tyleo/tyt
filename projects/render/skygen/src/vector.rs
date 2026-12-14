/// A direction or point in the sky's space, +Y up.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Vector {
    /// The x part.
    pub x: f64,

    /// The y part.
    pub y: f64,

    /// The z part.
    pub z: f64,
}

impl Vector {
    /// The vector of `x`, `y`, and `z`.
    pub const fn new(x: f64, y: f64, z: f64) -> Self {
        Self { x, y, z }
    }

    /// The direction at `azimuth` radians about the vertical from +Z toward
    /// +X, and `elevation` radians above the horizon.
    pub fn from_angles(azimuth: f64, elevation: f64) -> Self {
        Self::new(
            libm::sin(azimuth) * libm::cos(elevation),
            libm::sin(elevation),
            libm::cos(azimuth) * libm::cos(elevation),
        )
    }

    /// The sum of `self` and `other` scaled by `scale`.
    pub fn plus(self, other: Self, scale: f64) -> Self {
        Self::new(
            self.x + other.x * scale,
            self.y + other.y * scale,
            self.z + other.z * scale,
        )
    }

    /// The dot product.
    pub fn dot(self, other: Self) -> f64 {
        self.x * other.x + self.y * other.y + self.z * other.z
    }

    /// The cross product.
    pub fn cross(self, other: Self) -> Self {
        Self::new(
            self.y * other.z - self.z * other.y,
            self.z * other.x - self.x * other.z,
            self.x * other.y - self.y * other.x,
        )
    }

    /// The vector scaled to unit length.
    pub fn normalized(self) -> Self {
        let length = self.dot(self).sqrt();

        Self::new(self.x / length, self.y / length, self.z / length)
    }

    /// The elevation above the horizon in degrees.
    pub fn elevation(self) -> f64 {
        libm::asin(self.y.clamp(-1.0, 1.0)).to_degrees()
    }
}
