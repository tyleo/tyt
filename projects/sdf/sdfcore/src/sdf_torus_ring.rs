/// How much of its ring a `torus` keeps.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum SdfTorusRing {
    /// The arc between two angles around the axis, in degrees.
    Arc { from: f64, to: f64 },

    /// The whole ring.
    Full,
}
