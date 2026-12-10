use crate::{Error, quoted};
use std::str::FromStr;

/// One of the app's properties and its value, as `name=value`. The name
/// follows `debug.voxrenderbench.` and holds lowercase letters, digits, and
/// underscores. The value holds no single quote.
#[derive(Clone, Debug)]
pub struct PropertySetting {
    /// The name after `debug.voxrenderbench.`.
    pub name: String,

    /// The value.
    pub value: String,
}

impl FromStr for PropertySetting {
    type Err = Error;

    fn from_str(text: &str) -> Result<Self, Error> {
        let refused = || Error::Property {
            text: text.to_owned(),
        };

        let (name, value) = text.split_once('=').ok_or_else(refused)?;

        let named = !name.is_empty()
            && (name.chars()).all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_');

        if !named {
            return Err(refused());
        }

        quoted(value)?;

        Ok(PropertySetting {
            name: name.to_owned(),
            value: value.to_owned(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_setting_splits_at_its_first_equals_sign() {
        let setting: PropertySetting = "pin=table 4".parse().unwrap();

        assert_eq!(setting.name, "pin");
        assert_eq!(setting.value, "table 4");

        let setting: PropertySetting = "model=a=b".parse().unwrap();

        assert_eq!(setting.value, "a=b");
    }

    #[test]
    fn a_setting_takes_an_empty_value() {
        let setting: PropertySetting = "history=".parse().unwrap();

        assert_eq!(setting.value, "");
    }

    #[test]
    fn other_settings_are_refused() {
        for text in ["history", "=1", "History=1", "gpu.aim=9", "model=it's"] {
            assert!(text.parse::<PropertySetting>().is_err(), "{text:?} reads");
        }
    }
}
