/// The Mulberry32 generator: a seeded stream of numbers from `0` to below
/// `1`.
#[derive(Clone, Debug)]
pub struct Mulberry32(u32);

impl Mulberry32 {
    /// The stream `seed` starts.
    pub fn new(seed: u32) -> Self {
        Self(seed)
    }

    /// The stream's next number.
    pub fn next_f64(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x6d2b79f5);
        let mut t = (self.0 ^ (self.0 >> 15)).wrapping_mul(1 | self.0);
        t = t.wrapping_add((t ^ (t >> 7)).wrapping_mul(61 | t)) ^ t;

        f64::from(t ^ (t >> 14)) / 4294967296.0
    }
}

#[cfg(test)]
mod tests {
    use crate::Mulberry32;

    #[test]
    fn a_stream_matches_the_javascript_it_came_from() {
        let mut random = Mulberry32::new(1234);

        assert_eq!(
            [random.next_f64(), random.next_f64(), random.next_f64()],
            [0.07329497812315822, 0.7034119898453355, 0.9028560190927237]
        );
    }
}
