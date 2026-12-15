use meshdoc::material::MaterialRange;

/// `range` as an error states it.
pub fn range_expectation(range: MaterialRange) -> String {
    let interval = match range.max {
        Some(max) => format!("a number from {} to {max}", range.min),
        None if range.min == 0.0 => "a number of zero or more".to_owned(),
        None => format!("a number of at least {}", range.min),
    };

    if range.admits_zero {
        format!("0 or {interval}")
    } else {
        interval
    }
}
