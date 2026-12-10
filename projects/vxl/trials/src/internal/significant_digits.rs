/// `value` rounded to six significant digits, without trailing zeros, so
/// `0.035 * 100.0` reads `3.5`.
pub fn significant_digits(value: f64) -> String {
    if value == 0.0 {
        return "0".into();
    }

    let magnitude = value.abs().log10().floor() as i32;
    let decimals = (5 - magnitude).max(0) as usize;
    let text = format!("{value:.decimals$}");

    if text.contains('.') {
        text.trim_end_matches('0').trim_end_matches('.').into()
    } else {
        text
    }
}

#[cfg(test)]
mod tests {
    use crate::significant_digits;

    #[test]
    fn rounds_away_float_noise() {
        assert_eq!(significant_digits(0.035 * 100.0), "3.5");
        assert_eq!(significant_digits(0.025 * 100.0), "2.5");
        assert_eq!(significant_digits(2.0), "2");
        assert_eq!(significant_digits(0.1), "0.1");
        assert_eq!(significant_digits(0.005 * 1000.0), "5");
    }
}
