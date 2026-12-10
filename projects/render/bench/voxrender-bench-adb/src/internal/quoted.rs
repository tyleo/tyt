use crate::{Error, Result};

/// `text` between single quotes, as one word for the headset's shell.
/// Errors if `text` holds a single quote.
pub fn quoted(text: &str) -> Result<String> {
    if text.contains('\'') {
        return Err(Error::Quote {
            text: text.to_owned(),
        });
    }

    Ok(format!("'{text}'"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn text_goes_between_single_quotes() {
        assert_eq!(
            quoted("1340 355 1310 0 30 1").unwrap(),
            "'1340 355 1310 0 30 1'"
        );
        assert_eq!(quoted("").unwrap(), "''");
    }

    #[test]
    fn a_single_quote_is_refused() {
        assert!(matches!(quoted("it's"), Err(Error::Quote { .. })));
    }
}
