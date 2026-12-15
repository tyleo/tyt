use std::num::NonZeroU32;

/// Four octaves, the default `octaves` of a fractal noise.
pub fn four_octaves() -> NonZeroU32 {
    NonZeroU32::new(4).expect("4 is above zero")
}
