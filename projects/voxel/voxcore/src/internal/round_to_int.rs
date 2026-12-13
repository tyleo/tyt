use crate::int_in_domain;

/// `value` rounded to the nearest integer, halves away from zero, or `None`
/// if that lies outside the int value domain.
pub fn round_to_int(value: f64) -> Option<i64> {
    let rounded = value.round();

    // `as` saturates, and a saturated value lies outside the domain.
    let int = rounded as i64;

    (rounded.is_finite() && int_in_domain(&int)).then_some(int)
}

#[cfg(test)]
mod tests {
    use crate::round_to_int;

    #[test]
    fn halves_round_away_from_zero() {
        assert_eq!(round_to_int(2.5), Some(3));
        assert_eq!(round_to_int(-2.5), Some(-3));
        assert_eq!(round_to_int(2.4), Some(2));
    }

    #[test]
    fn a_value_past_the_domain_has_no_int() {
        assert_eq!(round_to_int(2.0_f64.powi(53)), None);
        assert_eq!(round_to_int(f64::INFINITY), None);
        assert_eq!(round_to_int(f64::NAN), None);
    }
}
