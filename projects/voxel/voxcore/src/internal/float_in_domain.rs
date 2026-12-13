/// Whether `value` is within the float value domain.
pub fn float_in_domain(value: &f64) -> bool {
    !value.is_nan()
}
