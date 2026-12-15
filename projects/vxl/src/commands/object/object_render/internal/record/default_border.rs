use ty_math::TySrgbU8;

/// The width in pixels of the border between a sheet's tiles when no flag or
/// profile sets one.
pub const DEFAULT_BORDER_WIDTH: u32 = 8;

/// The color of the border between a sheet's tiles when no flag or profile
/// sets one.
pub const DEFAULT_BORDER_COLOR: TySrgbU8 = TySrgbU8::new(128, 128, 128);
