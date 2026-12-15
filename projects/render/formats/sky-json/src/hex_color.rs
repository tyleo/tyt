use crate::SkyColor;

/// The channels of `text` written as `#RRGGBB`, or `None` for any other text.
pub fn hex_color(text: &str) -> Option<[u8; 3]> {
    let SkyColor([red, green, blue, _]) = text.parse().ok().filter(|_| text.len() == 7)?;

    Some([red, green, blue])
}
