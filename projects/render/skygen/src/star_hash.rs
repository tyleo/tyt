/// A hash of four integers from `0` to below `1`, for scattering stars.
pub fn star_hash(a: u32, b: u32, c: u32, d: u32) -> f64 {
    let mut h = (a ^ 0x9e3779b9).wrapping_mul(0x85ebca6b)
        ^ b.wrapping_add(0x632be5ab).wrapping_mul(0xc2b2ae35)
        ^ (c ^ 0x27d4eb2f).wrapping_mul(0x165667b1)
        ^ d.wrapping_add(0x7f4a7c15).wrapping_mul(0x9e3779b1);
    h ^= h >> 15;
    h = h.wrapping_mul(0x2c1b3c6d);
    h ^= h >> 12;
    h = h.wrapping_mul(0x297a2d39);
    h ^= h >> 15;

    f64::from(h) / 4294967296.0
}

#[cfg(test)]
mod tests {
    use crate::star_hash;

    #[test]
    fn a_hash_matches_the_javascript_it_came_from() {
        assert_eq!(star_hash(0, 0, 0, 5), 0.6012043985538185);
        assert_eq!(star_hash(4, 17, 99, 31), 0.09597113588824868);
    }
}
