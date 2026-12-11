use crate::{Error, Result};
use meshdoc::material::MaterialRange;

/// Errors unless `value` lies in `range`. The error reports the vocabulary
/// property `name`.
pub fn check_material_range(name: &str, value: f64, range: MaterialRange) -> Result<()> {
    if range.contains(value) {
        Ok(())
    } else {
        Err(Error::invalid(format!(
            "`{name}` is {value}, outside the range {range}"
        )))
    }
}
