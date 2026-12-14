use crate::INPUT;

/// A buffer of `length` bytes for the page to write the next call's input
/// into.
#[unsafe(no_mangle)]
pub extern "C" fn input(length: u32) -> *mut u8 {
    INPUT.with_borrow_mut(|input| {
        input.resize(length as usize, 0);
        input.as_mut_ptr()
    })
}
