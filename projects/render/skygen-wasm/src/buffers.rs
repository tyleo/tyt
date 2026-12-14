use skygen::SkygenImage;
use std::{cell::RefCell, collections::BTreeMap};

thread_local! {
    /// The bytes the page writes for the next call.
    pub static INPUT: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };

    /// The last generation's output.
    pub static OUTPUT: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };

    /// The images `add_image` kept, by path.
    pub static IMAGES: RefCell<BTreeMap<String, SkygenImage>> = const { RefCell::new(BTreeMap::new()) };
}
