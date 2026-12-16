/// How a point or spot light shades a view's faces.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum LampShading {
    /// The view bakes the light's diffuse part at each face corner as it
    /// builds. A face mixes its corners' light. A fragment costs the same
    /// under any count of baked lights. The faces show no highlight from
    /// the light.
    Baked,

    /// Each fragment shades under the light as the contract does.
    #[default]
    PerPixel,
}
