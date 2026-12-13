/// The number over 0 that `text` holds.
pub fn parse_positive(text: &str) -> Result<f64, String> {
    text.parse()
        .ok()
        .filter(|&number: &f64| number.is_finite() && number > 0.0)
        .ok_or_else(|| format!("{text:?} is not a number over 0"))
}
