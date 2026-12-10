use crate::operations::sdf_doc::ArgumentCheck;
use sdfcore::SdfShades;
use std::result::Result as StdResult;

/// Checks the arguments of the `shades` call `shades`.
pub fn check_shades(shades: &SdfShades) -> StdResult<(), String> {
    ArgumentCheck::new("shades").above_zero("spread", shades.spread)
}

#[cfg(test)]
mod tests {
    use crate::operations::sdf_doc::check_shades;
    use branded_id::U32Id;
    use sdfcore::SdfShades;
    use std::num::NonZeroU32;

    /// The error a call of shades `spread` apart reads.
    fn error(spread: f64) -> Option<String> {
        check_shades(&SdfShades {
            base_id: U32Id::from_u32(0),
            count: NonZeroU32::new(3).unwrap(),
            spread,
        })
        .err()
    }

    #[test]
    fn the_spread_is_above_zero() {
        assert_eq!(error(0.05), None);
        assert_eq!(
            error(0.0).as_deref(),
            Some("shades spread must be above zero, not 0")
        );
    }
}
