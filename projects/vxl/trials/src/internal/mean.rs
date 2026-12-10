/// The mean of `values`, which holds at least one.
pub fn mean(values: &[f64]) -> f64 {
    assert!(!values.is_empty(), "a mean takes at least one value");

    values.iter().sum::<f64>() / values.len() as f64
}
