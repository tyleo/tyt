use serde::{Deserialize, Serialize};
use std::str::FromStr;

/// The most bytes of a scene's tiles one page holds, 1024 or more.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, Serialize)]
#[serde(try_from = "u64", into = "u64")]
pub struct PageBytes(u64);

impl TryFrom<u64> for PageBytes {
    type Error = String;

    /// Accepts 1024 bytes or more.
    fn try_from(bytes: u64) -> Result<Self, Self::Error> {
        if bytes < 1024 {
            return Err(format!("`{bytes}` must be 1024 or more"));
        }

        Ok(PageBytes(bytes))
    }
}

impl From<PageBytes> for u64 {
    fn from(bytes: PageBytes) -> Self {
        bytes.0
    }
}

impl FromStr for PageBytes {
    type Err = String;

    /// Parses a whole number of 1024 or more.
    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let bytes = (text.parse::<u64>()).map_err(|_| format!("`{text}` is not a whole number"))?;

        PageBytes::try_from(bytes)
    }
}

#[cfg(test)]
mod tests {
    use crate::PageBytes;

    #[test]
    fn a_page_holds_1024_bytes_or_more() {
        assert_eq!("1024".parse(), PageBytes::try_from(1024));
        assert!("1023".parse::<PageBytes>().is_err());
        assert!(serde_json::from_str::<PageBytes>("1.5").is_err());
    }
}
