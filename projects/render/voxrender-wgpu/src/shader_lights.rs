/// Where a [`BoxView`](crate::BoxView)'s shader module finds its lights'
/// words in `lit`, and how its point and spot lights shade.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ShaderLights {
    /// How far past a cell's word its tint lies, or zero where the sun
    /// reaches a face whole.
    pub tints: u32,

    /// The first of the point and spot lights' words, or zero for a scene
    /// with none.
    pub lamps: u32,

    /// Whether some lamp's light bakes at each face corner.
    pub baked: bool,

    /// Whether some lamp shades per pixel.
    pub per_pixel: bool,
}
