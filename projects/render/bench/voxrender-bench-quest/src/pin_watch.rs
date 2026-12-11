use crate::{Error, Result};
use libc::{__system_property_get, PROP_VALUE_MAX, c_char};
use std::ffi::CStr;
use voxrender_bench::{HeadsetEye, ModelGallery, StandPin};

/// The system property that pins the gallery's view, as
/// [`StandPin::parse`] reads it.
const PIN: &CStr = c"debug.voxrenderbench.pin";

/// The system property that moves the gallery's view to a pin's stand
/// once, as [`ModelGallery::place`] does.
const PLACE: &CStr = c"debug.voxrenderbench.place";

/// The frames between two logs of the stand that holds the wearer's view.
const STAND_FRAMES: u32 = 600;

/// Reads the system properties that pin a gallery's view and move it each
/// frame. A read takes too few microseconds to change a frame's timing.
#[derive(Default)]
pub struct PinWatch {
    /// The pin's text at the last read.
    text: String,

    /// The place's text at the last read.
    place: String,

    /// Whether a pin holds the view.
    pinned: bool,

    /// The frames since the last log of the stand.
    frames: u32,
}

impl PinWatch {
    /// Pins `gallery`'s view, or moves it, as a property says once its text
    /// changes. Returns whether the view jumped. While no pin holds the
    /// view, logs the pin that holds what `eyes` see each [`STAND_FRAMES`]
    /// frames. Errors if a text holds no pin, and as
    /// [`ModelGallery::place`] does.
    pub fn watch(&mut self, gallery: &mut ModelGallery, eyes: &[HeadsetEye; 2]) -> Result<bool> {
        let text = property(PIN);
        let changed = text != self.text;

        if changed {
            let pin = StandPin::parse(&text).map_err(Error::Bench)?;

            match pin {
                Some(pin) => log::info!("pin: {pin}"),
                None => log::info!("pin: none"),
            }

            gallery.pin(pin);

            self.text = text;
            self.pinned = pin.is_some();
        }

        let place = property(PLACE);
        let moved = place != self.place;

        if moved {
            if let Some(pin) = StandPin::parse(&place).map_err(Error::Bench)? {
                log::info!("place: {pin}");

                gallery.place(pin).map_err(Error::Bench)?;
            }

            self.place = place;
        }

        self.frames += 1;

        if self.frames >= STAND_FRAMES
            && !self.pinned
            && let Some(stand) = gallery.stand()
        {
            log::info!("stand: {}", StandPin::holding(&stand, eyes));

            self.frames = 0;
        }

        Ok(changed || moved)
    }
}

/// The text of the system property `name`, empty while it is unset.
fn property(name: &CStr) -> String {
    let mut buffer = [0 as c_char; PROP_VALUE_MAX as usize];

    // SAFETY: `name` ends in a NUL. The call writes at most PROP_VALUE_MAX
    // bytes, the whole of `buffer`, and ends them in a NUL.
    let value = unsafe {
        __system_property_get(name.as_ptr(), buffer.as_mut_ptr());

        CStr::from_ptr(buffer.as_ptr())
    };

    value.to_string_lossy().trim().to_owned()
}
