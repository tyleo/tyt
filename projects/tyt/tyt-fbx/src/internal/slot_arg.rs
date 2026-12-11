use std::ffi::OsString;

/// A transform slot as a Blender script argument: the value, or `none` when
/// unset.
pub fn slot_arg(slot: Option<f64>) -> OsString {
    match slot {
        Some(value) => value.to_string().into(),
        None => "none".into(),
    }
}
