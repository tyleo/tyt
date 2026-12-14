use crate::Vector;

/// What a cumulus layer's placement reads from its recipe and its sky.
#[derive(Clone, Debug)]
pub struct CumulusPlacement<'a> {
    /// How many clouds.
    pub count: u32,

    /// The lowest elevation a cloud's base sits at, in degrees.
    pub lowest: f64,

    /// The highest.
    pub highest: f64,

    /// The scale of the clouds.
    pub size: f64,

    /// How much the bases darken.
    pub dark: f64,

    /// The elevation in degrees above which the clouds stand clear of the
    /// haze.
    pub haze: f64,

    /// The placement's seed.
    pub seed: u32,

    /// Each sprite's direction and the angle in radians the clouds keep
    /// from it. A sprite draws over the clouds in its own grid and would cut
    /// them raggedly.
    pub clear_of: &'a [(Vector, f64)],
}
