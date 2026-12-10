/// How a `rect` shapes its corners.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum SdfRectCorners {
    /// Corners cut by a straight edge that ends `leg` from each.
    Chamfer { leg: f64 },

    /// Corners rounded by `radius`. A radius of 0 keeps them square.
    Round { radius: f64 },
}
