use crate::{Domain, ElementwiseFunction, Fold, Reduction, Rounding, Scalar};

/// A reserved function name, by what it computes.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum Function {
    /// Lifts a value into a finer domain.
    Climb(Domain),

    /// Converts to a scalar, snapping by the rounding where it has one.
    Convert(Scalar, Option<Rounding>),

    Default,

    Elementwise(ElementwiseFunction),

    Fold(Fold),

    Mix,

    /// Reduces into a coarser domain.
    Reduce(Reduction, Domain),
}

/// Every function by its reserved name, in reserved-name order.
#[rustfmt::skip]
const NAMES: [(&str, Function); 60] = [
    ("r", Function::Elementwise(ElementwiseFunction::R)),
    ("rg", Function::Elementwise(ElementwiseFunction::Rg)),
    ("rgb", Function::Elementwise(ElementwiseFunction::Rgb)),
    ("rgba", Function::Elementwise(ElementwiseFunction::Rgba)),
    ("min", Function::Elementwise(ElementwiseFunction::Min)),
    ("max", Function::Elementwise(ElementwiseFunction::Max)),
    ("sum", Function::Reduce(Reduction::Sum, Domain::Plain)),
    ("avg", Function::Reduce(Reduction::Avg, Domain::Plain)),
    ("any", Function::Fold(Fold::Any)),
    ("all", Function::Fold(Fold::All)),
    ("abs", Function::Elementwise(ElementwiseFunction::Abs)),
    ("pow", Function::Elementwise(ElementwiseFunction::Pow)),
    ("mod", Function::Elementwise(ElementwiseFunction::Mod)),
    ("clamp", Function::Elementwise(ElementwiseFunction::Clamp)),
    ("lerp", Function::Elementwise(ElementwiseFunction::Lerp)),
    ("mix", Function::Mix),
    ("step", Function::Elementwise(ElementwiseFunction::Step)),
    ("smoothstep", Function::Elementwise(ElementwiseFunction::Smoothstep)),
    ("floor", Function::Elementwise(ElementwiseFunction::Floor)),
    ("ceil", Function::Elementwise(ElementwiseFunction::Ceil)),
    ("round", Function::Elementwise(ElementwiseFunction::Round)),
    ("f64", Function::Convert(Scalar::F64, None)),
    ("u8", Function::Convert(Scalar::U8, None)),
    ("u16", Function::Convert(Scalar::U16, None)),
    ("u32", Function::Convert(Scalar::U32, None)),
    ("ceil_u8", Function::Convert(Scalar::U8, Some(Rounding::Ceil))),
    ("ceil_u16", Function::Convert(Scalar::U16, Some(Rounding::Ceil))),
    ("ceil_u32", Function::Convert(Scalar::U32, Some(Rounding::Ceil))),
    ("floor_u8", Function::Convert(Scalar::U8, Some(Rounding::Floor))),
    ("floor_u16", Function::Convert(Scalar::U16, Some(Rounding::Floor))),
    ("floor_u32", Function::Convert(Scalar::U32, Some(Rounding::Floor))),
    ("round_u8", Function::Convert(Scalar::U8, Some(Rounding::Round))),
    ("round_u16", Function::Convert(Scalar::U16, Some(Rounding::Round))),
    ("round_u32", Function::Convert(Scalar::U32, Some(Rounding::Round))),
    ("dot", Function::Elementwise(ElementwiseFunction::Dot)),
    ("length", Function::Elementwise(ElementwiseFunction::Length)),
    ("distance", Function::Elementwise(ElementwiseFunction::Distance)),
    ("normalize", Function::Elementwise(ElementwiseFunction::Normalize)),
    ("cross", Function::Elementwise(ElementwiseFunction::Cross)),
    ("oklabFromRgb", Function::Elementwise(ElementwiseFunction::OklabFromRgb)),
    ("rgbFromOklab", Function::Elementwise(ElementwiseFunction::RgbFromOklab)),
    ("oklchFromRgb", Function::Elementwise(ElementwiseFunction::OklchFromRgb)),
    ("rgbFromOklch", Function::Elementwise(ElementwiseFunction::RgbFromOklch)),
    ("faceAvg", Function::Reduce(Reduction::Avg, Domain::Face)),
    ("faceMin", Function::Reduce(Reduction::Min, Domain::Face)),
    ("faceMax", Function::Reduce(Reduction::Max, Domain::Face)),
    ("faceSum", Function::Reduce(Reduction::Sum, Domain::Face)),
    ("voxelAvg", Function::Reduce(Reduction::Avg, Domain::Voxel)),
    ("voxelMin", Function::Reduce(Reduction::Min, Domain::Voxel)),
    ("voxelMax", Function::Reduce(Reduction::Max, Domain::Voxel)),
    ("voxelSum", Function::Reduce(Reduction::Sum, Domain::Voxel)),
    ("swatchAvg", Function::Reduce(Reduction::Avg, Domain::Swatch)),
    ("swatchMin", Function::Reduce(Reduction::Min, Domain::Swatch)),
    ("swatchMax", Function::Reduce(Reduction::Max, Domain::Swatch)),
    ("swatchSum", Function::Reduce(Reduction::Sum, Domain::Swatch)),
    ("swatch", Function::Climb(Domain::Swatch)),
    ("voxel", Function::Climb(Domain::Voxel)),
    ("face", Function::Climb(Domain::Face)),
    ("corner", Function::Climb(Domain::Corner)),
    ("default", Function::Default),
];

impl Function {
    /// The function a reserved name spells, if any.
    pub(crate) fn from_name(name: &str) -> Option<Function> {
        NAMES
            .into_iter()
            .find(|(reserved, _)| *reserved == name)
            .map(|(_, function)| function)
    }

    /// The reserved name.
    pub(crate) fn name(self) -> &'static str {
        NAMES
            .into_iter()
            .find(|(_, function)| *function == self)
            .map(|(name, _)| name)
            .expect("every function has a reserved name")
    }

    /// The argument counts the function takes.
    pub(crate) fn argument_counts(self) -> &'static [usize] {
        match self {
            Function::Elementwise(function) => elementwise_argument_counts(function),
            Function::Default => &[2],
            Function::Mix => &[3],
            _ => &[1],
        }
    }

    /// The argument counts, spelled for an error.
    pub(crate) fn arity(self) -> String {
        self.argument_counts()
            .iter()
            .map(usize::to_string)
            .collect::<Vec<_>>()
            .join(" or ")
    }

    /// Whether the function takes this many arguments.
    pub(crate) fn takes(self, count: usize) -> bool {
        self.argument_counts().contains(&count)
    }
}

/// The argument counts an elementwise function takes.
fn elementwise_argument_counts(function: ElementwiseFunction) -> &'static [usize] {
    match function {
        ElementwiseFunction::Min | ElementwiseFunction::Max => &[1, 2],

        ElementwiseFunction::Rg
        | ElementwiseFunction::Pow
        | ElementwiseFunction::Mod
        | ElementwiseFunction::Step
        | ElementwiseFunction::Dot
        | ElementwiseFunction::Distance
        | ElementwiseFunction::Cross => &[2],

        ElementwiseFunction::Rgb
        | ElementwiseFunction::Clamp
        | ElementwiseFunction::Lerp
        | ElementwiseFunction::Smoothstep => &[3],

        ElementwiseFunction::Rgba => &[4],

        _ => &[1],
    }
}

#[cfg(test)]
mod tests {
    use crate::{ElementwiseFunction, Function, function::NAMES};

    #[test]
    fn every_name_round_trips() {
        for (name, function) in NAMES {
            assert_eq!(Function::from_name(name), Some(function));
            assert_eq!(function.name(), name);
        }
    }

    #[test]
    fn an_unreserved_name_is_no_function() {
        assert_eq!(Function::from_name("albedo"), None);
        assert_eq!(Function::from_name("Min"), None);
    }

    #[test]
    fn min_and_max_take_one_or_two_arguments() {
        let min = Function::Elementwise(ElementwiseFunction::Min);
        let rgba = Function::Elementwise(ElementwiseFunction::Rgba);

        assert!(min.takes(1));
        assert!(min.takes(2));
        assert!(!min.takes(3));
        assert_eq!(min.arity(), "1 or 2");
        assert!(rgba.takes(4));
        assert!(!rgba.takes(3));
        assert_eq!(rgba.arity(), "4");
    }
}
