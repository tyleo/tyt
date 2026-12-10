use crate::{SeededRng, mean};

/// The share of `draws` random sign flips of `values` whose mean sits at least
/// as far from zero as the mean of `values`.
pub fn sign_flip_p(values: &[f64], draws: usize, rng: &mut SeededRng) -> f64 {
    let observed = mean(values).abs();
    let hits = (0..draws)
        .filter(|_| {
            let flipped: Vec<f64> = values.iter().map(|v| v * rng.sign()).collect();
            mean(&flipped).abs() >= observed - 1e-12
        })
        .count();

    hits as f64 / draws as f64
}

#[cfg(test)]
mod tests {
    use crate::{SeededRng, sign_flip_p};

    #[test]
    fn a_consistent_lean_reads_as_unlikely() {
        let values = [1.0; 12];
        let p = sign_flip_p(&values, 20_000, &mut SeededRng::new(0));

        // Only the two all-same flips reach the observed mean: 2 / 4096.
        assert!(p < 0.002, "p = {p}");
    }

    #[test]
    fn zero_differences_always_reach_the_observed_mean() {
        assert_eq!(sign_flip_p(&[0.0, 0.0], 100, &mut SeededRng::new(0)), 1.0);
    }
}
