use crate::hermite_value;

/// The lowest and highest values the curve [`hermite_value`] draws reaches
/// across its stretch, or `None` if it can overflow. The extremes sit at the
/// ends or where the slope is zero.
pub fn hermite_range(start: f64, start_slope: f64, end: f64, end_slope: f64) -> Option<(f64, f64)> {
    // The slope is `3a t^2 + 2b t + c`.
    let a = 2.0 * start + start_slope - 2.0 * end + end_slope;

    let b = 3.0 * end - 3.0 * start - 2.0 * start_slope - end_slope;

    let c = start_slope;

    if !(a.is_finite() && b.is_finite()) {
        return None;
    }

    let mut fractions = vec![0.0, 1.0];

    if a == 0.0 {
        if b != 0.0 {
            fractions.push(-c / (2.0 * b));
        }
    } else {
        let discriminant = b * b - 3.0 * a * c;

        if discriminant >= 0.0 {
            let root = discriminant.sqrt();

            fractions.push((-b + root) / (3.0 * a));

            fractions.push((-b - root) / (3.0 * a));
        }
    }

    let mut range: Option<(f64, f64)> = None;

    for fraction in fractions {
        if !(0.0..=1.0).contains(&fraction) {
            continue;
        }

        let value = hermite_value(start, start_slope, end, end_slope, fraction);

        if !value.is_finite() {
            return None;
        }

        range = Some(match range {
            Some((low, high)) => (low.min(value), high.max(value)),
            None => (value, value),
        });
    }

    range
}

#[cfg(test)]
mod tests {
    use crate::hermite_range;

    #[test]
    fn a_straight_curve_spans_its_ends() {
        assert_eq!(hermite_range(1.0, 2.0, 3.0, 2.0), Some((1.0, 3.0)));
    }

    #[test]
    fn a_curve_with_one_turn_finds_it() {
        let (low, high) = hermite_range(1.0, -6.0, 1.0, 6.0).unwrap();

        assert!((low + 0.5).abs() < 1e-12, "{low}");
        assert_eq!(high, 1.0);
    }

    #[test]
    fn a_curve_with_two_turns_finds_both() {
        let (low, high) = hermite_range(0.0, 3.0, 0.0, 3.0).unwrap();

        let turn = 0.5 / 3.0_f64.sqrt();

        assert!((low + turn).abs() < 1e-12, "{low}");
        assert!((high - turn).abs() < 1e-12, "{high}");
    }

    #[test]
    fn a_curve_that_overflows_has_no_range() {
        assert_eq!(hermite_range(0.0, f64::MAX, 0.0, f64::MAX), None);
    }
}
