/// The median of `values`, which holds at least one: the mean of the middle
/// two for an even count.
pub fn median(values: &[f64]) -> f64 {
    assert!(!values.is_empty(), "a median takes at least one value");

    let mut sorted = values.to_vec();
    sorted.sort_by(f64::total_cmp);
    let middle = sorted.len() / 2;

    if sorted.len() % 2 == 1 {
        sorted[middle]
    } else {
        (sorted[middle - 1] + sorted[middle]) / 2.0
    }
}

#[cfg(test)]
mod tests {
    use crate::median;

    #[test]
    fn an_even_count_takes_the_middle_two() {
        assert_eq!(median(&[3.0, 1.0, 2.0]), 2.0);
        assert_eq!(median(&[4.0, 1.0, 2.0, 3.0]), 2.5);
    }
}
