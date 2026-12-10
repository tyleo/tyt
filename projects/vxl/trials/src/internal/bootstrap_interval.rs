use crate::{SeededRng, mean};

/// The 95% bootstrap interval of the mean of `values` over `draws`
/// resamples.
pub fn bootstrap_interval(values: &[f64], draws: usize, rng: &mut SeededRng) -> (f64, f64) {
    let mut means: Vec<f64> = (0..draws)
        .map(|_| {
            let sample: Vec<f64> = values.iter().map(|_| rng.choose(values)).collect();
            mean(&sample)
        })
        .collect();
    means.sort_by(f64::total_cmp);

    (means[means.len() / 40], means[means.len() * 39 / 40])
}
