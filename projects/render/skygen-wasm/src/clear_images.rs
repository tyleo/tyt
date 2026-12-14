use crate::IMAGES;

/// Forgets the images `add_image` kept.
#[unsafe(no_mangle)]
pub extern "C" fn clear_images() {
    IMAGES.with_borrow_mut(|images| images.clear());
}
