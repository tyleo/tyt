use crate::NamedCliValue;

/// The flag's value, else the profile element's, else `default`.
pub fn flag_or_profile<T>(flag: Option<T>, profile: Option<NamedCliValue<T>>, default: T) -> T {
    flag.or(profile.map(|named| named.0)).unwrap_or(default)
}
