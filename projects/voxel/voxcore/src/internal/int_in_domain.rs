/// The largest magnitude an int value may carry: `2^53 - 1`, the widest span a
/// consumer reading numbers as doubles keeps exact.
const MAX_INT_MAGNITUDE: i64 = (1 << 53) - 1;

/// Whether `value` is within the int value domain.
pub fn int_in_domain(value: &i64) -> bool {
    (-MAX_INT_MAGNITUDE..=MAX_INT_MAGNITUDE).contains(value)
}
