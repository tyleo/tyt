/// An 8-bit sRGB color.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct Srgb(pub [u8; 3]);

impl Srgb {
    /// The color `hex` holds as `#RRGGBB`. Validation guarantees the form.
    pub fn parse(hex: &str) -> Self {
        let channel = |at: usize| {
            u8::from_str_radix(&hex[at..at + 2], 16).expect("validation checks colors are #RRGGBB")
        };

        Self([channel(1), channel(3), channel(5)])
    }

    /// The channel `byte` in linear light.
    pub fn decode(byte: u8) -> f64 {
        let value = f64::from(byte) / 255.0;

        if value <= 0.04045 {
            value / 12.92
        } else {
            libm::pow((value + 0.055) / 1.055, 2.4)
        }
    }

    /// The nearest byte to the linear channel `value`, clamped to the
    /// gamut.
    pub fn encode(value: f64) -> u8 {
        let value = value.clamp(0.0, 1.0);
        let encoded = if value <= 0.0031308 {
            value * 12.92
        } else {
            1.055 * libm::pow(value, 1.0 / 2.4) - 0.055
        };

        (encoded * 255.0).round() as u8
    }

    /// The color in linear light.
    pub fn to_linear(self) -> [f64; 3] {
        self.0.map(Self::decode)
    }

    /// The nearest color to the linear `color`, clamped to the gamut.
    pub fn from_linear(color: [f64; 3]) -> Self {
        Self(color.map(Self::encode))
    }
}
