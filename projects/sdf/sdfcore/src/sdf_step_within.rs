use crate::BSdfShape3d;
use branded_id::U32Id;

/// The bound of a `coat`.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum SdfStepWithin {
    /// No bound.
    Anywhere,

    /// The cells of a shape.
    Shape(U32Id<BSdfShape3d>),
}

impl SdfStepWithin {
    /// The shape bounding the coat, or `None` for no bound.
    pub fn shape_id(self) -> Option<U32Id<BSdfShape3d>> {
        match self {
            SdfStepWithin::Anywhere => None,
            SdfStepWithin::Shape(shape_id) => Some(shape_id),
        }
    }
}
