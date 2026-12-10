use crate::{Error, Result};
use libc::{__system_property_get, PROP_VALUE_MAX, c_char};
use std::ffi::CStr;
use voxrender_bench::{HeadsetEye, ModelGallery, StandPin};

/// The system property that pins the gallery's view, as
/// [`StandPin::parse`] reads it.
const PIN: &CStr = c"debug.voxrenderbench.pin";

/// The frames between two logs of the stand that holds the wearer's view.
const STAND_FRAMES: u32 = 600;

/// Reads the system property that pins a gallery's view each frame. A
/// read takes too few microseconds to change a frame's timing.
#[derive(Default)]
pub struct PinWatch {
    /// The property's text at the last read.
    text: String,

    /// Whether a pin holds the view.
    pinned: bool,

    /// The frames since the last log of the stand.
    frames: u32,
}

impl PinWatch {
    /// Pins `gallery`'s view as the property says once its text changes,
    /// and returns whether it changed. While no pin holds the view, logs
    /// the pin that holds what `eyes` see each [`STAND_FRAMES`] frames.
    /// Errors if the text holds no pin.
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

        self.frames += 1;

        if self.frames >= STAND_FRAMES
            && !self.pinned
            && let Some(stand) = gallery.stand()
        {
            log::info!("stand: {}", StandPin::holding(&stand, eyes));

            self.frames = 0;
        }

        Ok(changed)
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
