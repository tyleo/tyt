use crate::Function;

/// A function computed entry by entry over its arguments.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum ElementwiseFunction {
    Abs,

    Ceil,

    Clamp,

    Cross,

    Distance,

    Dot,

    Floor,

    Length,

    Lerp,

    Max,

    Min,

    Mod,

    Normalize,

    OklabFromRgb,

    OklchFromRgb,

    Pow,

    R,

    Rg,

    Rgb,

    Rgba,

    RgbFromOklab,

    RgbFromOklch,

    Round,

    Smoothstep,

    Step,
}

impl ElementwiseFunction {
    /// The reserved name.
    pub(crate) fn name(self) -> &'static str {
        Function::Elementwise(self).name()
    }
}
