use crate::Numeric;

/// An unsigned component type, widened to `u64` for the checked arithmetic.
pub trait Unsigned: Numeric + Ord + Into<u64> + TryFrom<u64> {
    /// The largest value.
    const MAX: Self;

    /// The value as a `u64`.
    fn to_u64(self) -> u64 {
        self.into()
    }

    /// The value from a `u64`, none where it does not fit.
    fn from_u64(value: u64) -> Option<Self> {
        Self::try_from(value).ok()
    }
}

impl Unsigned for u8 {
    const MAX: Self = u8::MAX;
}

impl Unsigned for u16 {
    const MAX: Self = u16::MAX;
}

impl Unsigned for u32 {
    const MAX: Self = u32::MAX;
}
