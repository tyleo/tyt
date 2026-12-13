/// The number over 0 and at most 1 that `text` holds.
pub fn parse_part(text: &str) -> Result<f64, String> {
    text.parse()
        .ok()
        .filter(|&part: &f64| part > 0.0 && part <= 1.0)
        .ok_or_else(|| format!("{text:?} is not a number over 0 and at most 1"))
}
