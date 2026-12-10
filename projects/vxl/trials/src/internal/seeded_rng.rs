/// A small deterministic random source, SplitMix64, so a statistic reads the
/// same on every run.
#[derive(Clone, Debug)]
pub struct SeededRng {
    state: u64,
}

impl SeededRng {
    /// A source seeded with `seed`.
    pub fn new(seed: u64) -> SeededRng {
        SeededRng { state: seed }
    }

    /// The next 64 random bits.
    pub fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);

        z ^ (z >> 31)
    }

    /// 1 or -1 with even odds.
    pub fn sign(&mut self) -> f64 {
        if self.next_u64() >> 63 == 0 {
            1.0
        } else {
            -1.0
        }
    }

    /// One of `values`, each as likely.
    pub fn choose(&mut self, values: &[f64]) -> f64 {
        let index = ((u128::from(self.next_u64()) * values.len() as u128) >> 64) as usize;

        values[index]
    }
}

#[cfg(test)]
mod tests {
    use crate::SeededRng;

    #[test]
    fn one_seed_draws_one_sequence() {
        let (mut a, mut b) = (SeededRng::new(0), SeededRng::new(0));

        for _ in 0..10 {
            assert_eq!(a.next_u64(), b.next_u64());
        }
    }

    #[test]
    fn choose_reaches_every_value() {
        let mut rng = SeededRng::new(0);
        let values = [1.0, 2.0, 3.0];
        let mut seen = [false; 3];

        for _ in 0..100 {
            seen[rng.choose(&values) as usize - 1] = true;
        }

        assert_eq!(seen, [true; 3]);
    }
}
