#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};
use std::{
    fmt::{Display, Formatter, Result as FmtResult},
    str::FromStr,
};

/// A sky's color as `#RRGGBB`, or `#RRGGBBAA` with an alpha: RGBA channels
/// with alpha 255 when the text gives none.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(
    feature = "serde",
    derive(Deserialize, Serialize),
    serde(try_from = "String", into = "String")
)]
pub struct SkyColor(pub [u8; 4]);

impl Display for SkyColor {
    /// Writes `#RRGGBB` for an opaque color and `#RRGGBBAA` for any other.
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        let SkyColor([red, green, blue, alpha]) = *self;

        write!(f, "#{red:02X}{green:02X}{blue:02X}")?;

        if alpha != u8::MAX {
            write!(f, "{alpha:02X}")?;
        }

        Ok(())
    }
}

impl FromStr for SkyColor {
    type Err = String;

    /// Parses `#RRGGBB` or `#RRGGBBAA`.
    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let digits = (text.strip_prefix('#'))
            .filter(|digits| matches!(digits.len(), 6 | 8))
            .filter(|digits| digits.chars().all(|digit| digit.is_ascii_hexdigit()))
            .ok_or_else(|| format!("`{text}` is not a color as #RRGGBB or #RRGGBBAA"))?;

        let channel = |at: usize| {
            digits.get(at..at + 2).map_or(u8::MAX, |pair| {
                u8::from_str_radix(pair, 16).expect("hex digits")
            })
        };

        Ok(SkyColor([channel(0), channel(2), channel(4), channel(6)]))
    }
}

impl TryFrom<String> for SkyColor {
    type Error = String;

    fn try_from(text: String) -> Result<Self, Self::Error> {
        text.parse()
    }
}

impl From<SkyColor> for String {
    fn from(color: SkyColor) -> Self {
        color.to_string()
    }
}

#[cfg(test)]
mod tests {
    use crate::SkyColor;

    #[test]
    fn a_color_takes_an_alpha_or_is_opaque() {
        assert_eq!("#9EC6EA".parse(), Ok(SkyColor([0x9E, 0xC6, 0xEA, 255])));
        assert_eq!("#9ec6ea00".parse(), Ok(SkyColor([0x9E, 0xC6, 0xEA, 0])));

        for text in ["9EC6EA", "#9EC6E", "#9EC6EAF", "#9EC6EG"] {
            assert!(text.parse::<SkyColor>().is_err(), "{text}");
        }

        assert_eq!(SkyColor([0x9E, 0xC6, 0xEA, 255]).to_string(), "#9EC6EA");
        assert_eq!(SkyColor([0x9E, 0xC6, 0xEA, 0]).to_string(), "#9EC6EA00");
    }
}
