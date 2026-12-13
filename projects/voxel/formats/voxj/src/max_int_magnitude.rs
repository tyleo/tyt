/// The largest magnitude an int value may carry: `2^53 - 1`, the widest span a
/// consumer reading numbers as doubles keeps exact.
pub const MAX_INT_MAGNITUDE: i64 = (1 << 53) - 1;
