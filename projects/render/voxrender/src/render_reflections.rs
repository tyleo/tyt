/// What a sky's reflections read.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RenderReflections {
    /// The scene's hemisphere lights.
    Hemisphere,

    /// The sky's pixels, times its strength.
    Sky,
}
