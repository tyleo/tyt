use crate::{Error, Result};

/// The value of the flag `option`, or else the profile's. Errors when neither
/// sets one.
pub fn required<T>(flag: Option<T>, profile: Option<T>, option: &'static str) -> Result<T> {
    flag.or(profile).ok_or(Error::Unset {
        options: vec![option],
    })
}
