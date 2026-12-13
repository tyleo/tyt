/// The number of 0 or more that `text` holds.
pub fn parse_detail(text: &str) -> Result<f64, String> {
    text.parse()
        .ok()
        .filter(|&detail: &f64| detail.is_finite() && detail >= 0.0)
        .ok_or_else(|| format!("{text:?} is not a number of 0 or more"))
}
