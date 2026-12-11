/// The distinct values of `values` in first-seen order, with the index of the
/// distinct value each value takes.
pub fn distinct_values<T: PartialEq>(values: impl Iterator<Item = T>) -> (Vec<T>, Vec<usize>) {
    let mut distinct = Vec::new();

    let indices = values
        .map(|value| {
            distinct
                .iter()
                .position(|known| *known == value)
                .unwrap_or_else(|| {
                    distinct.push(value);
                    distinct.len() - 1
                })
        })
        .collect();

    (distinct, indices)
}
