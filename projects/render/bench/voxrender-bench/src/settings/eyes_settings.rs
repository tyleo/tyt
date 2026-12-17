/// How the Quest app draws the headset's eyes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EyesSettings {
    /// Whether the app draws the runtime's foveated inset.
    pub insets: bool,

    /// The eyes' detail under the inset, in multiples of the inset's.
    pub eyes_detail: f64,

    /// The part of the eyes' recommended size the app draws along each side.
    pub scale: f64,
}
