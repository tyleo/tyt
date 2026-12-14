use crate::OUTPUT;

/// Points at the last generation's output, whose length `generate`
/// returned.
#[unsafe(no_mangle)]
pub extern "C" fn output() -> *const u8 {
    OUTPUT.with_borrow(|output| output.as_ptr())
}
