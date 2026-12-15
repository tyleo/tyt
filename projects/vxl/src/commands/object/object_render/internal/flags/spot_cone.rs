/// glTF's widest outer cone half-angle, in degrees.
const MAX_OUTER_CONE: f64 = 90.0;

/// A spot light's cone half-angles in degrees. The inner angle is below the
/// outer, which is at most `90`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SpotCone {
    pub(crate) inner: f64,

    pub(crate) outer: f64,
}

impl SpotCone {
    /// The cone from `inner` to `outer`. Errors unless the inner angle is
    /// below the outer, which is at most `90`. The error message continues
    /// after the light's name.
    pub(crate) fn new(inner: f64, outer: f64) -> Result<SpotCone, String> {
        if !(inner < outer && outer <= MAX_OUTER_CONE) {
            return Err(format!(
                "cone runs from {inner} to {outer} degrees, and the inner angle is below the \
                 outer, which is at most {MAX_OUTER_CONE}"
            ));
        }

        Ok(SpotCone { inner, outer })
    }
}
